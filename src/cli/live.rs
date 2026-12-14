use super::args::LiveTarget;
use super::load_catalog;
use super::output::{NO_CATALOG_ENTRY, plain_text, preview, print_entry, print_row};
use hipp::ddcci::address::Address;
use hipp::ddcci::capabilities::Capabilities;
use hipp::reads::capture::{Capture, DecodedReading};
use hipp::reads::policy::{ReadOptions, ReadPolicy};
use hipp::reads::result::{Entry, Status};
use hipp::transport::linux::session;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{self, IsTerminal, Write};
use std::path::Path;
use std::time::{Duration, Instant};

pub(super) fn live(
    catalog_path: Option<&Path>,
    target: LiveTarget,
    mut options: ReadOptions,
    address: Option<Address>,
    dry_run: bool,
    raw: bool,
    capture_path: Option<&Path>,
) -> Result<(), String> {
    let catalog = load_catalog(catalog_path)?;
    let policy_for = |identity: &_, model: Option<&str>, capabilities: Option<&Capabilities>| {
        ReadPolicy::resolve_with_capabilities(&catalog, identity, model, capabilities)
    };
    let scan = address.is_none();
    let extended_get = matches!(address, Some(Address::Extended(_)));
    let full_scan = scan && !options.vendor;
    let should_read_firmware =
        |policy: &ReadPolicy, required| required || (full_scan && policy.firmware_read().is_ok());
    if dry_run {
        let (identity, model, bus) =
            session::preview_target(&target.connector, target.bus, target.allow_missing_edid)?;
        let policy = policy_for(&identity, model.as_deref(), None)?;
        let versions: BTreeSet<_> = catalog.firmware_versions(&identity).collect();
        let read_firmware = should_read_firmware(&policy, !versions.is_empty());
        let mut conditional = Vec::new();
        for version in versions {
            let mut variant = identity.clone();
            variant.firmware = version.into();
            conditional.push(policy_for(&variant, model.as_deref(), None)?);
        }
        preview(
            &target.connector,
            bus,
            &policy,
            options,
            &conditional,
            catalog.needs_capabilities(&identity, model.as_deref()),
            read_firmware,
        );
        return Ok(());
    }

    session::handle_interrupts()?;
    let mut session = target.open()?;
    if target.allow_missing_edid {
        eprintln!(
            "WARNING: --allow-missing-edid: target identity is unverified; generic MCCS definitions only; no read is a confirmation of monitor support."
        );
    }
    let mut capture = capture_path.map(|_| Capture {
        monitor: session.identity().clone(),
        model_name: session.model_name().map(str::to_owned),
        capabilities: None,
        complete: false,
        probe: options.probe,
        readings: BTreeMap::new(),
    });
    let mut decoded = BTreeMap::new();
    let mut notices = Vec::new();
    let mut complete = true;
    let mut stop = false;
    let mut capabilities = None;
    let requires_capabilities =
        catalog.needs_capabilities(session.identity(), session.model_name());
    if scan || extended_get || requires_capabilities {
        if scan {
            eprintln!("Reading monitor capabilities on i2c-{}...", session.bus());
        }
        let parsed = match session.read_capabilities() {
            Ok(text) => {
                let parsed = catalog
                    .parse_capabilities(session.identity(), session.model_name(), &text)
                    .map_err(|error| format!("invalid monitor capabilities: {error}"));
                if let Some(capture) = &mut capture {
                    capture.capabilities = Some(text);
                }
                parsed
            }
            Err(error) => {
                stop = error.must_stop();
                Err(format!("monitor capabilities unavailable: {error}"))
            }
        };
        match parsed {
            Ok(parsed) => capabilities = Some(parsed),
            Err(error) if requires_capabilities && !scan => {
                return Err(format!("catalog selection needs capabilities: {error}"));
            }
            Err(error) => {
                eprintln!("{}", plain_text(&error));
                if requires_capabilities && !stop {
                    eprintln!(
                        "Continuing with directly readable catalog registers selected without capabilities."
                    );
                    options.probe = false;
                }
                complete &=
                    !extended_get && !requires_capabilities && capture_path.is_none() && !stop;
            }
        }
    }
    if scan && options.probe && capabilities.is_some() {
        eprintln!(
            "Probing beyond monitor capabilities; unadvertised replies may contain stale data."
        );
    }
    let live_policy_for = |session: &session::Session| {
        policy_for(
            session.identity(),
            session.model_name(),
            capabilities.as_ref(),
        )
    };
    let mut policy = live_policy_for(&session)?;
    let mut firmware = None;
    let firmware_address = Address::Vcp(0xC9);
    let requires_firmware = catalog
        .firmware_versions(session.identity())
        .next()
        .is_some();
    if !stop && should_read_firmware(&policy, requires_firmware) {
        if scan {
            eprintln!("Reading firmware (C9)...");
        }
        let mut entry = Entry::pending(policy.profile.register(firmware_address));
        match session.read_firmware(&policy) {
            Ok(sample) => {
                if sample.reply.result_code == 0 {
                    policy = live_policy_for(&session)?;
                } else {
                    notices.push("C9: firmware readback unsupported; firmware is unknown".into());
                    complete &= !requires_firmware;
                }
                let register = policy.profile.register(firmware_address);
                entry = Entry::pending(register);
                entry.observations.push(sample);
                entry.evaluate(register);
            }
            Err(error) => {
                stop = error.must_stop();
                complete &= !requires_firmware && !stop;
                notices.push(format!("C9: firmware unknown ({error})"));
                error.record(&mut entry);
            }
        }
        firmware = Some(entry);
    }

    if scan
        && !policy.supports_extended()
        && capabilities.as_ref().is_some_and(|caps| {
            caps.advertised_addresses()
                .any(|address| matches!(address, Address::Extended(_)))
        })
    {
        notices.push("No catalog definitions for the advertised extended registers.".into());
        complete = false;
    }
    let mut plan = if let Some(address) = address {
        BTreeMap::from([(address, policy.decide(address, options.probe))])
    } else {
        policy.scan(options)
    };
    if firmware.is_some() {
        plan.remove(&firmware_address);
    }
    let name_width = plan
        .keys()
        .filter_map(|address| {
            policy
                .profile
                .register(*address)
                .map(|register| register.name.as_str())
        })
        .chain(firmware.iter().filter_map(|entry| entry.name.as_deref()))
        .map(|name| plain_text(name).chars().count())
        .max()
        .unwrap_or(0)
        .max(NO_CATALOG_ENTRY.len());
    let planned = plan.values().filter(|decision| decision.is_ok()).count();
    if scan && planned != 0 && !stop {
        eprintln!("Scanning {planned} register candidates...");
    }
    println!(
        "{} / FW {} / {} / i2c-{}",
        plain_text(&policy.profile.model),
        plain_text(&policy.profile.monitor.firmware),
        plain_text(&target.connector),
        session.bus(),
    );
    print_row(
        "Address",
        "VCP bytes",
        "Status",
        "Register",
        "Value",
        name_width,
    );
    let mut attempted = 0;
    let mut last_update = Instant::now();
    let terminal_progress =
        scan && io::stderr().is_terminal() && std::env::var("TERM").as_deref() != Ok("dumb");
    let mut progress_visible = false;
    let mut counts = BTreeMap::new();
    let mut get_error = None;
    let mut report = |register, entry: &Entry, read_attempted| {
        if let Some(capture) = &mut capture {
            capture.record(register, entry);
            if entry.reason.is_none() && !entry.observations.is_empty() {
                decoded.insert(register, DecodedReading::from(entry));
            }
        }
        *counts.entry(entry.status).or_insert(0_u32) += 1;
        if raw
            || !scan
            || !matches!(
                entry.status,
                Status::Skipped | Status::Unsupported | Status::NotReached
            )
        {
            if progress_visible {
                eprint!("\r\x1b[2K");
                progress_visible = false;
            }
            print_entry(register, entry, raw, name_width);
        }
        if Some(register) == address
            && (matches!(
                entry.status,
                Status::Skipped
                    | Status::Error
                    | Status::Unsupported
                    | Status::Inconsistent
                    | Status::NotReached
                    | Status::Unknown
            ) || (entry.status == Status::Uncorrelated && entry.candidate_value.is_none()))
        {
            let reason = entry.reason.as_deref().unwrap_or(entry.status.label());
            get_error = Some(format!("{register}: {reason}"));
        }
        if terminal_progress && read_attempted {
            attempted += 1;
            if attempted == 1
                || attempted == planned
                || last_update.elapsed() >= Duration::from_secs(1)
            {
                eprint!("\r\x1b[2KScan {attempted}/{planned}");
                let _ = io::stderr().flush();
                progress_visible = true;
                last_update = Instant::now();
            }
        }
    };
    if let Some(entry) = firmware {
        report(firmware_address, &entry, false);
    }
    let mut context_samples = BTreeMap::new();
    let stopped = session::execute_plan(
        &policy.profile,
        plan,
        |_, decision, entry| {
            session.read_entry(&policy.profile, decision, &mut context_samples, entry)
        },
        report,
        stop,
    );
    if progress_visible {
        eprint!("\r\x1b[2K");
    }
    complete &= !stop && stopped.is_none();
    if let Some((path, mut capture)) = capture_path.zip(capture) {
        capture.monitor = session.identity().clone();
        capture.complete = complete;
        capture.probe = options.probe;
        let (raw, expected) = capture
            .save(path, &decoded)
            .map_err(|error| error.to_string())?;
        eprintln!(
            "Saved {} and {}",
            plain_text(&raw.display().to_string()),
            plain_text(&expected.display().to_string())
        );
    }
    notices.extend(stopped);
    for notice in notices {
        eprintln!("{}", plain_text(&notice));
    }
    if raw {
        for attempt in session.take_diagnostics() {
            eprintln!(
                "{}: {} {}",
                attempt.request,
                plain_text(&attempt.error),
                attempt.raw_frame.as_deref().unwrap_or("")
            );
        }
    }
    let totals = counts
        .iter()
        .map(|(status, count)| format!("{count} {}", status.label()))
        .collect::<Vec<_>>();
    if !totals.is_empty() {
        println!("{}", totals.join(", "));
    }
    if counts.contains_key(&Status::Uncorrelated) {
        println!("Replies without a matching item ID do not confirm a value; * marks a candidate.");
    }
    if !complete {
        return Err("read did not complete".into());
    }
    get_error.map_or(Ok(()), Err)
}
