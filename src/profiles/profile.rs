use super::{
    matching::{ReadAdvertisement, Selector},
    register::Register,
};
use crate::ddcci::address::Address;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct MonitorModel {
    #[serde(rename = "mfg")]
    pub manufacturer: String,
    pub product_code: u16,
    pub firmware: String,
}

impl MonitorModel {
    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.manufacturer.len() != 3
            || !self.manufacturer.bytes().all(|b| b.is_ascii_uppercase())
            || self.firmware.trim().is_empty()
        {
            return Err("expected a three-letter EDID manufacturer and a firmware version".into());
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PictureMode {
    pub value: u16,
    pub label: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ModelSettings {
    pub enabled_registers: BTreeSet<Address>,
    pub picture_mode_register: Address,
    pub picture_modes: Vec<PictureMode>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ModelSupport {
    pub brand: String,
    pub names: BTreeSet<String>,
    pub settings: ModelSettings,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ModelMetadata {
    pub name: String,
    /// Additional table data for offline inspection, separate from live capabilities.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub details: BTreeMap<String, serde_json::Value>,
}

pub(crate) fn matches_display_name(
    brand: &str,
    names: &BTreeSet<String>,
    name: Option<&str>,
) -> bool {
    let Some(name) = name else { return false };
    let mut parts = name.split_whitespace();
    matches!((parts.next(), parts.next(), parts.next()), (Some(actual_brand), Some(model), None)
        if actual_brand.eq_ignore_ascii_case(brand)
        && names.iter().any(|name| model.eq_ignore_ascii_case(name)))
}

#[derive(Debug)]
pub struct Profile {
    pub model: String,
    pub monitor: MonitorModel,
    pub product_line: Option<String>,
    pub(crate) product_line_rules: Vec<Selector>,
    pub family_id: Option<String>,
    pub layer_ids: Vec<String>,
    pub(crate) read_advertisement: Vec<ReadAdvertisement>,
    pub model_support: Option<ModelSupport>,
    pub model_metadata: Option<ModelMetadata>,
    pub registers: Vec<Register>,
}

impl Profile {
    pub(crate) fn validate_model_name(&self, model_name: Option<&str>) -> Result<(), String> {
        if let Some(model) = &self.model_support
            && !matches_display_name(&model.brand, &model.names, model_name)
        {
            return Err("display name does not match the selected model profile".into());
        }
        if let (Some(expected), Some(name)) = (&self.product_line, model_name)
            && !self
                .product_line_rules
                .iter()
                .any(|rule| rule.matches_identity(&self.monitor, Some(name.trim())))
        {
            return Err(format!(
                "display name does not match product line {expected}"
            ));
        }
        Ok(())
    }

    pub(crate) fn validate_model_support(&self) -> Result<(), String> {
        let Some(model) = &self.model_support else {
            return Ok(());
        };
        let settings = &model.settings;
        if model.names.is_empty()
            || model.brand.is_empty()
            || !settings
                .enabled_registers
                .contains(&settings.picture_mode_register)
            || settings
                .enabled_registers
                .iter()
                .any(|address| self.register(*address).is_none())
        {
            return Err("invalid model register set".into());
        }
        let mut values = BTreeSet::new();
        if settings.picture_modes.is_empty()
            || settings
                .picture_modes
                .iter()
                .any(|mode| mode.label.trim().is_empty() || !values.insert(mode.value))
        {
            return Err("missing or duplicate model picture modes".into());
        }
        Ok(())
    }

    pub fn register(&self, address: Address) -> Option<&Register> {
        self.registers
            .iter()
            .find(|register| register.address == address)
    }
}
