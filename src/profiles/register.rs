use super::{access::Access, measurement::Measurement, value_format::ValueFormat};
use crate::ddcci::{address::Address, frames::VcpBytes};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Register {
    pub address: Address,
    pub name: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub allow_zero_item: bool,
    #[serde(default)]
    pub format: ValueFormat,
    #[serde(default, skip_serializing_if = "BTreeSet::is_empty")]
    pub excluded_values: BTreeSet<u16>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub access: Option<Access>,
}

impl Register {
    pub(crate) fn finalize_access(&mut self) {
        self.access.get_or_insert_default().normalize_write_risk();
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.name.trim().is_empty() {
            return Err(format!("incomplete definition for {}", self.address));
        }
        if !self.format.is_valid(self.address) {
            return Err(format!("invalid value format for {}", self.address));
        }
        if self.allow_zero_item && !matches!(self.address, Address::Extended(_)) {
            return Err(format!("{} has no extended item tag", self.address));
        }
        if let Some(access) = &self.access {
            access.validate(self.address)?;
        }
        Ok(())
    }

    pub fn measurement(&self, bytes: VcpBytes) -> Option<Measurement> {
        if self.excluded_values.contains(&bytes.current()) {
            return None;
        }
        match &self.format {
            ValueFormat::Numeric(format) => format.measure(bytes),
            ValueFormat::Enum { labels, part, .. } => labels
                .iter()
                .find(|label| label.value == part.select(bytes.current()))?
                .measurement
                .clone(),
            _ => None,
        }
    }

    pub fn interpret_reply(&self, bytes: VcpBytes) -> Option<String> {
        self.interpret_reply_with_context(bytes, None)
    }

    pub fn interpret_reply_with_context(
        &self,
        bytes: VcpBytes,
        context: Option<(Address, VcpBytes)>,
    ) -> Option<String> {
        if self.excluded_values.contains(&bytes.current()) {
            return None;
        }
        self.format.interpret(bytes, context)
    }
}
