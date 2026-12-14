use crate::profiles::profile::MonitorModel;
use serde::Serialize;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

const DRM: &str = "/sys/class/drm";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum BusSource {
    ConnectorChild,
    DdcLink,
}

#[derive(Debug, Serialize)]
pub struct Bus {
    pub number: u32,
    pub source: BusSource,
    pub device_present: bool,
    pub adapter_name: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct Connector {
    pub name: String,
    pub driver: Option<String>,
    pub monitor: Option<MonitorModel>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model_name: Option<String>,
    pub edid_error: Option<String>,
    pub buses: Vec<Bus>,
    pub preferred_bus: Option<u32>,
    #[serde(skip)]
    edid: Vec<u8>,
}

pub fn discover() -> Result<Vec<Connector>, String> {
    discover_in(Path::new(DRM))
}

fn discover_in(drm: &Path) -> Result<Vec<Connector>, String> {
    let entries = fs::read_dir(drm).map_err(|error| format!("{}: {error}", drm.display()))?;
    let mut connectors = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| format!("{}: {error}", drm.display()))?;
        if let Some(connector) = read_connected(&entry.path())? {
            connectors.push(connector);
        }
    }
    connectors.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(connectors)
}

fn read_connected(path: &Path) -> Result<Option<Connector>, String> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    if !name.starts_with("card")
        || !name.contains('-')
        || !fs::read_to_string(path.join("status")).is_ok_and(|status| status.trim() == "connected")
    {
        return Ok(None);
    }

    let edid = fs::read(path.join("edid"));
    let parsed = match &edid {
        Ok(bytes) => edid_identity(bytes),
        Err(error) => Err(format!("cannot read DRM EDID: {error}")),
    };
    let (monitor, edid_error) = match parsed {
        Ok(identity) => (Some(identity), None),
        Err(error) => (None, Some(error)),
    };
    let model_name = monitor
        .as_ref()
        .and_then(|_| edid_model_name(edid.as_deref().ok()?));
    let card = name.split_once('-').map_or(name, |(card, _)| card);
    let driver = path
        .with_file_name(card)
        .join("device/driver")
        .canonicalize()
        .ok()
        .and_then(|driver| driver.file_name()?.to_str().map(str::to_owned));

    let candidates = candidate_paths(path)?;
    let preferred_bus = match candidates
        .iter()
        .filter(|(_, (source, _))| *source == BusSource::ConnectorChild)
        .map(|(bus, _)| *bus)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [bus] => Some(*bus),
        [] if candidates.len() == 1 => candidates.keys().next().copied(),
        _ => None,
    };
    let buses = candidates
        .into_iter()
        .map(|(number, (source, adapter))| Bus {
            number,
            source,
            device_present: device_path(number).exists(),
            adapter_name: fs::read_to_string(adapter.join("name"))
                .ok()
                .map(|name| name.trim().into()),
        })
        .collect();
    Ok(Some(Connector {
        name: name.into(),
        driver,
        monitor,
        model_name,
        edid_error,
        buses,
        preferred_bus,
        edid: edid.unwrap_or_default(),
    }))
}

fn candidate_paths(path: &Path) -> Result<BTreeMap<u32, (BusSource, PathBuf)>, String> {
    let mut candidates = BTreeMap::new();
    if let Ok(ddc) = path.join("ddc").canonicalize()
        && let Some(bus) = bus_number(&ddc)
    {
        candidates.insert(bus, (BusSource::DdcLink, ddc));
    }
    let entries = fs::read_dir(path).map_err(|error| format!("{}: {error}", path.display()))?;
    for entry in entries {
        let child = entry
            .map_err(|error| format!("{}: {error}", path.display()))?
            .path();
        if let Some(bus) = bus_number(&child) {
            candidates.insert(bus, (BusSource::ConnectorChild, child));
        }
    }
    Ok(candidates)
}

fn bus_number(path: &Path) -> Option<u32> {
    path.file_name()?
        .to_str()?
        .strip_prefix("i2c-")?
        .parse()
        .ok()
}

pub(super) fn device_path(bus: u32) -> PathBuf {
    PathBuf::from(format!("/dev/i2c-{bus}"))
}

fn edid_identity(bytes: &[u8]) -> Result<MonitorModel, String> {
    let base = bytes.get(..128).ok_or("missing or truncated DRM EDID")?;
    if !base.starts_with(&[0, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0])
        || base.iter().copied().fold(0u8, u8::wrapping_add) != 0
    {
        return Err("invalid DRM EDID header or checksum".into());
    }
    let id = u16::from_be_bytes([base[8], base[9]]);
    let letters = [(id >> 10) & 31, (id >> 5) & 31, id & 31];
    if !letters.iter().all(|letter| (1..=26).contains(letter)) {
        return Err("invalid EDID manufacturer ID".into());
    }
    Ok(MonitorModel {
        manufacturer: letters
            .into_iter()
            .map(|letter| (b'A' - 1 + letter as u8) as char)
            .collect(),
        product_code: u16::from_le_bytes([base[10], base[11]]),
        firmware: "unknown".into(),
    })
}

fn edid_model_name(bytes: &[u8]) -> Option<String> {
    // The base EDID's display-name descriptor is FC. Ignore serial and text descriptors.
    let (descriptors, _) = bytes.get(54..126)?.as_chunks::<18>();
    descriptors.iter().find_map(|descriptor| {
        let name = descriptor.strip_prefix(&[0, 0, 0, 0xFC, 0])?;
        let name = name.split(|byte| matches!(byte, b'\n' | 0)).next()?;
        let name = std::str::from_utf8(name).ok()?.trim();
        (!name.is_empty()
            && name
                .bytes()
                .all(|byte| byte.is_ascii_graphic() || byte == b' '))
        .then(|| name.to_owned())
    })
}

pub(super) struct Target {
    pub connector: Connector,
    pub bus: u32,
    allow_missing_edid: bool,
}

impl Target {
    pub(super) fn select(
        connector: &str,
        bus: Option<u32>,
        allow_missing_edid: bool,
    ) -> Result<Self, String> {
        let mut connectors = discover()?;
        let index = connectors
            .iter()
            .position(|entry| entry.name == connector)
            .ok_or_else(|| format!("{connector}: no connected DRM connector"))?;
        let connector = connectors.remove(index);
        let bus = bus.or(connector.preferred_bus).ok_or_else(|| {
            if connector.buses.is_empty() {
                format!("{}: driver exposes no I²C adapter", connector.name)
            } else {
                format!(
                    "{}: ambiguous I²C mapping; choose an associated adapter with --bus",
                    connector.name
                )
            }
        })?;
        if connector.monitor.is_none() && !allow_missing_edid {
            return Err(format!(
                "{}: cannot verify target ({})",
                connector.name,
                connector.edid_error.as_deref().unwrap_or("missing EDID")
            ));
        }
        if !connector
            .buses
            .iter()
            .any(|candidate| candidate.number == bus)
        {
            return Err(format!(
                "{}: i2c-{bus} is not associated with this connector",
                connector.name
            ));
        }
        if let Some(other) = connectors
            .iter()
            .find(|other| other.buses.iter().any(|entry| entry.number == bus))
        {
            return Err(format!(
                "i2c-{bus} is also associated with {}; target is ambiguous",
                other.name
            ));
        }
        Ok(Self {
            connector,
            bus,
            allow_missing_edid,
        })
    }

    pub(super) fn verify(&self) -> Result<(), String> {
        let current = Self::select(
            &self.connector.name,
            Some(self.bus),
            self.allow_missing_edid,
        )?;
        if current.connector.edid != self.connector.edid {
            return Err(format!(
                "{}: EDID changed during DDC/CI operation",
                self.connector.name
            ));
        }
        Ok(())
    }
}
