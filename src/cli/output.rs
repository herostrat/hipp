#[cfg(target_os = "linux")]
use hipp::ddcci::address::Address;
#[cfg(target_os = "linux")]
use hipp::profiles::access::ReadWhen;
#[cfg(target_os = "linux")]
use hipp::reads::{
    policy::{ReadOptions, ReadPolicy},
    result::{Entry, Status},
};
use std::borrow::Cow;

pub(super) fn print_json(data: &impl serde::Serialize) -> Result<(), String> {
    println!(
        "{}",
        serde_json::to_string_pretty(data).map_err(|error| error.to_string())?
    );
    Ok(())
}

pub(super) fn plain_text(text: &str) -> Cow<'_, str> {
    if !text.chars().any(char::is_control) {
        return Cow::Borrowed(text);
    }
    let mut escaped = String::new();
    for character in text.chars() {
        if character.is_control() {
            escaped.extend(character.escape_debug());
        } else {
            escaped.push(character);
        }
    }
    Cow::Owned(escaped)
}

#[cfg(target_os = "linux")]
pub(super) fn preview(
    connector: &str,
    bus: u32,
    policy: &ReadPolicy,
    options: ReadOptions,
    conditional: &[ReadPolicy],
    needs_capabilities: bool,
    read_firmware: bool,
) {
    println!(
        "{} / {} / i2c-{bus} — scan plan (no I²C requests)",
        plain_text(&policy.profile.model),
        plain_text(connector)
    );
    if needs_capabilities {
        println!(
            "Preflight: read monitor capabilities to select catalog layers and advertised features."
        );
    } else {
        println!("Preflight: request monitor capabilities.");
    }
    if read_firmware {
        match policy.firmware_read() {
            Ok(()) if conditional.is_empty() => println!("Preflight: read firmware (C9)."),
            Ok(()) => {
                println!("Preflight: read firmware (C9) to select firmware-specific definitions.")
            }
            Err(reason) => println!("Preflight: C9 skipped ({}).", plain_text(&reason)),
        }
    }
    if policy.supports_extended() {
        println!("Extended candidates below are read only if advertised.");
    }
    let baseline = policy.preview_scan(options);
    let firmware_address = Address::Vcp(0xC9);
    let is_preflight = |address| read_firmware && address == firmware_address;
    let readable = baseline
        .iter()
        .filter(|(address, decision)| !is_preflight(**address) && decision.is_ok())
        .count();
    println!("Baseline with firmware unknown ({readable} candidate reads after preflight):");
    for (&address, decision) in &baseline {
        if !is_preflight(address) {
            preview_entry(address, decision);
        }
    }
    for variant in conditional {
        println!(
            "Changes if C9 reports FW {}:",
            plain_text(&variant.profile.monitor.firmware)
        );
        for (address, decision) in variant.preview_scan(options) {
            if is_preflight(address) {
                continue;
            }
            if baseline.get(&address) != Some(&decision) {
                preview_entry(address, &decision);
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn preview_entry(address: Address, decision: &Result<Option<&ReadWhen>, String>) {
    match decision {
        Ok(condition) => match condition {
            Some(condition) => println!(
                "{address}: read if {} is one of {:?}",
                condition.register, condition.values
            ),
            None if matches!(address, Address::Extended(_)) => {
                println!("{address}: read if advertised")
            }
            None => println!("{address}: read"),
        },
        Err(reason) => println!("{address}: skip ({})", plain_text(reason)),
    }
}

#[cfg(target_os = "linux")]
pub(super) const NO_CATALOG_ENTRY: &str = "Not in catalog";

#[cfg(target_os = "linux")]
pub(super) fn print_row(
    address: &str,
    bytes: &str,
    status: &str,
    name: &str,
    value: &str,
    name_width: usize,
) {
    let name = plain_text(name);
    let value = plain_text(value);
    println!("{address:<7} {bytes:<11} {status:<8} {name:<name_width$} {value}");
}

#[cfg(target_os = "linux")]
pub(super) fn print_entry(address: Address, entry: &Entry, raw: bool, name_width: usize) {
    let bytes = entry
        .observations
        .first()
        .map_or_else(|| "-".into(), |sample| sample.reply.bytes.to_string());
    let value = entry
        .value
        .as_deref()
        .or(entry.candidate_value.as_deref())
        .unwrap_or("-");
    let status = match entry.status {
        Status::Uncorrelated if entry.candidate_value.is_some() => "decoded*",
        Status::Uncorrelated if !entry.observations.is_empty() => "raw*",
        status => status.label(),
    };
    let name = entry
        .name
        .as_deref()
        .unwrap_or(if entry.status == Status::Unknown {
            NO_CATALOG_ENTRY
        } else {
            "-"
        });
    print_row(
        &address.to_string(),
        &bytes,
        status,
        name,
        value,
        name_width,
    );
    if let Some(reason) = &entry.reason {
        println!("         {}", plain_text(reason));
    }
    if raw {
        if let Some(sample) = &entry.prerequisite {
            println!(
                "         prerequisite {} | {}",
                sample.address, sample.observation.raw_frame
            );
        }
        if let Some(sample) = &entry.decode_context {
            println!(
                "         decode context {} | {}",
                sample.address, sample.observation.raw_frame
            );
        }
        for sample in &entry.observations {
            println!("         {} | {}", sample.reply.bytes, sample.raw_frame);
        }
    }
}
