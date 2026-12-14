use crate::ddcci::address::Address;
use crate::profiles::value_format::ValueFormat;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessMode {
    ReadOnly,
    ReadWrite,
    WriteOnly,
    Action,
    Selector,
    Status,
    Echo,
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WriteRisk {
    Reversible,
    Disruptive,
    Destructive,
    NotApplicable,
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DataKind {
    Scalar,
    Bitfield,
    Table,
    LookupTable,
    Selector,
    #[default]
    Unknown,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WritePolicy {
    Forbidden,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Access {
    pub mode: AccessMode,
    pub write_risk: WriteRisk,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write_policy: Option<WritePolicy>,
    pub data_kind: DataKind,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub direct_read_blocked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub read_when: Option<ReadWhen>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub conditions: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub documented_range: Option<[u16; 2]>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub selectors: BTreeMap<String, Selector>,
}

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReadWhen {
    pub register: Address,
    pub values: std::collections::BTreeSet<u16>,
}

impl ReadWhen {
    pub fn allows(&self, result_code: u8, value: u16) -> bool {
        result_code == 0 && self.values.contains(&value)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Selector {
    pub name: String,
    pub format: ValueFormat,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access: Option<AccessMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write_risk: Option<WriteRisk>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub documented_range: Option<[u16; 2]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl Access {
    pub(super) fn validate(&self, address: Address) -> Result<(), String> {
        if let Some(condition) = &self.read_when
            && (!matches!(condition.register, Address::Vcp(_)) || condition.values.is_empty())
        {
            return Err(format!("{address}: invalid read prerequisite"));
        }
        if self.documented_range.is_some_and(|[low, high]| low > high) {
            return Err(format!("{address}: invalid documented range"));
        }
        for (key, selector) in &self.selectors {
            if !matches!(key.len(), 2 | 4)
                || !key.bytes().all(|byte| byte.is_ascii_hexdigit())
                || selector.name.trim().is_empty()
                || !selector.format.is_valid(address)
                || selector
                    .documented_range
                    .is_some_and(|[low, high]| low > high)
            {
                return Err(format!("{address}: invalid selector {key}"));
            }
        }
        Ok(())
    }

    pub(crate) fn direct_read_block(&self) -> Option<&'static str> {
        if self.direct_read_blocked {
            return Some("direct read explicitly blocked by the catalog");
        }
        match (self.mode, self.data_kind) {
            (AccessMode::WriteOnly, _) => Some("write-only register"),
            (AccessMode::Action, _) => Some("action register"),
            (AccessMode::Selector, _) | (_, DataKind::Selector) => Some("selector register"),
            (AccessMode::Echo, _) => Some("known echo"),
            (_, DataKind::Table | DataKind::LookupTable) => {
                Some("requires a table/LUT read protocol")
            }
            _ => None,
        }
    }

    pub fn supports_get_vcp(&self) -> bool {
        !self.direct_read_blocked
            && matches!(
                self.mode,
                AccessMode::ReadOnly | AccessMode::ReadWrite | AccessMode::Status
            )
            && matches!(self.data_kind, DataKind::Scalar | DataKind::Bitfield)
    }

    pub(crate) fn normalize_write_risk(&mut self) {
        if matches!(
            self.mode,
            AccessMode::ReadOnly | AccessMode::Status | AccessMode::Echo
        ) && self.write_risk == WriteRisk::Reversible
        {
            self.write_risk = WriteRisk::NotApplicable;
        }
    }
}
