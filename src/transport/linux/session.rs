use super::{
    discovery::{Target, device_path},
    i2c::{I2cAdapter, I2cMethod},
};
use crate::ddcci::address::Address;
use crate::ddcci::frames::{
    ReadRequest, ReplyError, ReplyQuality, capabilities_fragment, decode_reply,
};
use crate::profiles::profile::{MonitorModel, Profile};
use crate::reads::policy::{ReadDecision, ReadPolicy};
use crate::reads::result::{Entry, Observation, Prerequisite, Status};
use std::collections::BTreeMap;
use std::fmt;
use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

const VCP_FRAME_SIZE: usize = 12;
const MAX_REPLY_SIZE: usize = 39;
const MAX_CAPABILITIES: usize = 4096;
const ATTEMPTS: usize = 3;
const BETWEEN_REQUESTS: Duration = Duration::from_millis(50);
const MAX_CONSECUTIVE_FAILURES: usize = 3;
static INTERRUPTED: AtomicBool = AtomicBool::new(false);

extern "C" fn interrupt(_: libc::c_int) {
    INTERRUPTED.store(true, Ordering::Relaxed);
}

pub fn handle_interrupts() -> Result<(), String> {
    // SAFETY: the handler only stores to a lock-free atomic flag.
    if unsafe { libc::signal(libc::SIGINT, interrupt as *const () as libc::sighandler_t) }
        == libc::SIG_ERR
    {
        return Err(format!(
            "cannot install SIGINT handler: {}",
            io::Error::last_os_error()
        ));
    }
    Ok(())
}

pub fn preview_target(
    connector: &str,
    bus: Option<u32>,
    allow_missing_edid: bool,
) -> Result<(MonitorModel, Option<String>, u32), String> {
    let target = Target::select(connector, bus, allow_missing_edid)?;
    let identity = target
        .connector
        .monitor
        .clone()
        .unwrap_or_else(generic_monitor_identity);
    Ok((identity, target.connector.model_name, target.bus))
}

fn generic_monitor_identity() -> MonitorModel {
    MonitorModel {
        manufacturer: "UNK".into(),
        product_code: 0,
        firmware: "unknown".into(),
    }
}

pub struct Session {
    target: Target,
    identity: MonitorModel,
    adapter: I2cAdapter,
    diagnostics: Vec<AttemptDiagnostic>,
}

pub struct AttemptDiagnostic {
    pub request: String,
    pub error: String,
    pub raw_frame: Option<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum FailureKind {
    Transport,
    NoValue,
    Uncorrelated,
    Stop,
    Skipped,
}

#[derive(Debug)]
pub struct ReadFailure {
    kind: FailureKind,
    detail: String,
}

impl ReadFailure {
    pub fn must_stop(&self) -> bool {
        self.kind == FailureKind::Stop
    }

    pub fn record(self, entry: &mut Entry) {
        entry.status = match self.kind {
            FailureKind::Skipped => Status::Skipped,
            FailureKind::Uncorrelated => Status::Uncorrelated,
            FailureKind::Stop if entry.observations.is_empty() => Status::NotReached,
            _ => Status::Error,
        };
        entry.reason = Some(self.detail);
    }
}

impl fmt::Display for ReadFailure {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.detail)
    }
}

impl Session {
    pub fn open(
        connector: &str,
        bus: Option<u32>,
        method: I2cMethod,
        delay_ms: u64,
        allow_missing_edid: bool,
    ) -> Result<Self, String> {
        if !(40..=500).contains(&delay_ms) {
            return Err("DDC/CI reply delay must be between 40 and 500 ms".into());
        }
        let target = Target::select(connector, bus, allow_missing_edid)?;
        let identity = target
            .connector
            .monitor
            .clone()
            .unwrap_or_else(generic_monitor_identity);
        let path = device_path(target.bus);
        let adapter = I2cAdapter::open(&path, method, Duration::from_millis(delay_ms), || {
            target.verify()
        })?;
        Ok(Self {
            target,
            identity,
            adapter,
            diagnostics: Vec::new(),
        })
    }

    pub fn bus(&self) -> u32 {
        self.target.bus
    }

    pub fn identity(&self) -> &MonitorModel {
        &self.identity
    }

    pub fn model_name(&self) -> Option<&str> {
        self.target.connector.model_name.as_deref()
    }

    pub fn read_firmware(&mut self, policy: &ReadPolicy) -> Result<Observation, ReadFailure> {
        self.verify_profile(&policy.profile)?;
        policy.firmware_read().map_err(skipped)?;
        let response = self.read_vcp(Address::Vcp(0xC9), false)?;
        if response.reply.result_code == 0 {
            let bytes = response.reply.bytes;
            self.identity.firmware = format!("{}.{}", bytes.sh, bytes.sl);
        }
        Ok(response)
    }

    pub fn read_capabilities(&mut self) -> Result<String, ReadFailure> {
        let caps = collect_capabilities(|offset| {
            self.request(
                ReadRequest::Capabilities(offset),
                MAX_REPLY_SIZE,
                format!("capabilities offset {offset}"),
                |raw| {
                    capabilities_fragment(offset, raw)
                        .map(<[u8]>::to_vec)
                        .map_err(ReplyError::from)
                },
            )
            .map(|(fragment, _)| fragment)
        })?;
        Ok(caps)
    }

    pub fn take_diagnostics(&mut self) -> Vec<AttemptDiagnostic> {
        std::mem::take(&mut self.diagnostics)
    }

    pub fn read_entry(
        &mut self,
        profile: &Profile,
        decision: &ReadDecision<'_>,
        context_samples: &mut BTreeMap<Address, Observation>,
        entry: &mut Entry,
    ) -> Result<(), ReadFailure> {
        self.verify_profile(profile)?;
        let address = decision.address;
        if let Some(condition) = decision.prerequisite {
            let sample = self.read_vcp(condition.register, false)?;
            let allowed = condition.allows(sample.reply.result_code, sample.reply.bytes.current());
            entry.prerequisite = Some(Prerequisite {
                address: condition.register,
                observation: sample,
            });
            if !allowed {
                return Err(skipped(format!(
                    "{address}: read requires {} to be one of {:?}",
                    condition.register, condition.values
                )));
            }
        }
        let first = match context_samples.remove(&address) {
            Some(sample) => {
                self.verify_target()?;
                sample
            }
            None => self.read_vcp(address, decision.allow_zero_item)?,
        };
        let needs_repeat = first.reply.quality() == ReplyQuality::Uncorrelated;
        entry.observations.push(first);
        if needs_repeat {
            entry
                .observations
                .push(self.read_vcp(address, decision.allow_zero_item)?);
        }
        if entry.observations[0].reply.result_code == 0
            && let Some((selector, cacheable)) = decision.context
        {
            match self.read_vcp(selector, false) {
                Ok(observation) => {
                    // A scan visits addresses in order. A confirmed context reading can
                    // also serve as the later standalone result, but never as a guard.
                    if selector > address
                        && observation.reply.quality() == ReplyQuality::Supported
                        && cacheable
                    {
                        context_samples.insert(selector, observation.clone());
                    }
                    entry.decode_context = Some(Prerequisite {
                        address: selector,
                        observation,
                    })
                }
                Err(error) if error.must_stop() => return Err(error),
                Err(_) => {} // Preserve the primary read even if the decoder has no context.
            }
        }
        Ok(())
    }

    fn verify_profile(&self, profile: &Profile) -> Result<(), ReadFailure> {
        let detail = if profile.monitor != self.identity {
            Some("read policy does not match the live monitor identity".into())
        } else {
            profile.validate_model_name(self.model_name()).err()
        };
        match detail {
            Some(detail) => Err(ReadFailure {
                kind: FailureKind::Stop,
                detail,
            }),
            None => Ok(()),
        }
    }

    fn verify_target(&self) -> Result<(), ReadFailure> {
        let result = if INTERRUPTED.load(Ordering::Relaxed) {
            Err("interrupted".into())
        } else {
            self.target.verify()
        };
        result.map_err(|detail| ReadFailure {
            kind: FailureKind::Stop,
            detail,
        })
    }

    fn read_vcp(
        &mut self,
        address: Address,
        allow_zero_item: bool,
    ) -> Result<Observation, ReadFailure> {
        let (reply, raw_frame) = self.request(
            ReadRequest::Vcp(address),
            VCP_FRAME_SIZE,
            address.to_string(),
            |raw| decode_reply(address, raw, allow_zero_item),
        )?;
        Ok(Observation { reply, raw_frame })
    }

    fn request<T>(
        &mut self,
        request: ReadRequest,
        reply_size: usize,
        label: String,
        decode: impl Fn(&[u8]) -> Result<T, ReplyError>,
    ) -> Result<(T, String), ReadFailure> {
        let mut diagnostics = Vec::new();
        let expose_frame = !matches!(request, ReadRequest::Capabilities(_));
        let result = read_with_retries(
            request.frame(),
            reply_size,
            decode,
            |frame, raw| {
                // Revalidate immediately before sending, including after any wait or retry.
                self.verify_target()
                    .map_err(|error| AttemptError::Target(error.detail))?;
                let result = self
                    .adapter
                    .exchange(frame, raw)
                    .map_err(AttemptError::Transaction);
                self.target.verify().map_err(AttemptError::Target)?;
                thread::sleep(BETWEEN_REQUESTS);
                result
            },
            |error, raw_frame| {
                diagnostics.push(AttemptDiagnostic {
                    request: label.clone(),
                    error,
                    raw_frame: raw_frame.filter(|_| expose_frame),
                });
            },
        );
        self.diagnostics.extend(diagnostics);
        result
    }
}

fn skipped(detail: String) -> ReadFailure {
    ReadFailure {
        kind: FailureKind::Skipped,
        detail,
    }
}

pub fn execute_plan<'a>(
    profile: &Profile,
    plan: BTreeMap<Address, Result<ReadDecision<'a>, String>>,
    mut read: impl FnMut(Address, &ReadDecision<'a>, &mut Entry) -> Result<(), ReadFailure>,
    mut report: impl FnMut(Address, &Entry, bool),
    mut stop: bool,
) -> Option<String> {
    let mut stop_reason = None;
    let mut failures = 0;
    for (address, decision) in plan {
        let mut entry = Entry::pending(profile.register(address));
        let decision = match decision {
            Ok(decision) => decision,
            Err(reason) => {
                entry.status = Status::Skipped;
                entry.reason = Some(reason);
                report(address, &entry, false);
                continue;
            }
        };
        if stop {
            report(address, &entry, false);
            continue;
        }
        let Err(error) = read(address, &decision, &mut entry) else {
            entry.evaluate(decision.register);
            failures = 0;
            report(address, &entry, true);
            continue;
        };
        let kind = error.kind;
        if error.must_stop() {
            stop_reason = Some(error.to_string());
            stop = true;
        }
        error.record(&mut entry);
        match kind {
            FailureKind::Skipped | FailureKind::Stop => {}
            FailureKind::Transport | FailureKind::NoValue | FailureKind::Uncorrelated => {
                failures = if kind == FailureKind::Transport {
                    failures + 1
                } else {
                    0
                };
                if failures >= MAX_CONSECUTIVE_FAILURES {
                    stop_reason = Some(format!(
                        "stopped after {failures} consecutive transport failures"
                    ));
                    stop = true;
                }
            }
        }
        report(address, &entry, true);
    }
    stop_reason
}

fn collect_capabilities(
    mut read_fragment: impl FnMut(u16) -> Result<Vec<u8>, ReadFailure>,
) -> Result<String, ReadFailure> {
    let invalid = |detail: &str| ReadFailure {
        kind: FailureKind::NoValue,
        detail: detail.into(),
    };
    let mut bytes = Vec::new();
    for _ in 0..=MAX_CAPABILITIES.div_ceil(16) {
        let fragment = read_fragment(bytes.len() as u16)?;
        let end = fragment.iter().position(|byte| *byte == 0);
        bytes.extend_from_slice(&fragment[..end.unwrap_or(fragment.len())]);
        if bytes.len() > MAX_CAPABILITIES {
            return Err(invalid("capabilities exceed the 4096-byte limit"));
        }
        if fragment.is_empty() || end.is_some() {
            if bytes.is_empty()
                || !bytes
                    .iter()
                    .all(|byte| byte.is_ascii_graphic() || byte.is_ascii_whitespace())
            {
                return Err(invalid("empty or non-ASCII DDC/CI capabilities"));
            }
            return String::from_utf8(bytes).map_err(|_| invalid("invalid UTF-8 capabilities"));
        }
    }
    Err(invalid("too many DDC/CI capabilities fragments"))
}

enum AttemptError {
    Target(String),
    Transaction(String),
}

fn read_with_retries<T>(
    mut frame: Vec<u8>,
    reply_size: usize,
    decode: impl Fn(&[u8]) -> Result<T, ReplyError>,
    mut exchange: impl FnMut(&mut [u8], &mut [u8]) -> Result<usize, AttemptError>,
    mut report: impl FnMut(String, Option<String>),
) -> Result<(T, String), ReadFailure> {
    let mut hard_error = None;
    let mut item_mismatch = None;
    for _ in 0..ATTEMPTS {
        let mut raw = vec![0; reply_size];
        match exchange(&mut frame, &mut raw) {
            Ok(size) => {
                let raw = &raw[..size];
                let hex = raw
                    .iter()
                    .map(|byte| format!("{byte:02X}"))
                    .collect::<Vec<_>>()
                    .join(" ");
                match decode(raw) {
                    Ok(decoded) => return Ok((decoded, hex)),
                    Err(error) => {
                        let detail = error.to_string();
                        match error {
                            ReplyError::ItemMismatch { .. } => item_mismatch = Some(detail.clone()),
                            ReplyError::Invalid(error) => hard_error = Some(error),
                            ReplyError::NullReply => {}
                        }
                        report(detail, Some(hex));
                    }
                }
            }
            Err(AttemptError::Transaction(error)) => {
                hard_error = Some(error.clone());
                report(error, None);
            }
            Err(AttemptError::Target(detail)) => {
                return Err(ReadFailure {
                    kind: FailureKind::Stop,
                    detail,
                });
            }
        }
    }
    let (kind, detail) = match (hard_error, item_mismatch) {
        (Some(error), _) => (FailureKind::Transport, error),
        (None, Some(error)) => (FailureKind::Uncorrelated, error),
        (None, None) => (
            FailureKind::NoValue,
            "monitor returned only null replies".into(),
        ),
    };
    Err(ReadFailure {
        kind,
        detail: format!("{detail} after {ATTEMPTS} attempts"),
    })
}
