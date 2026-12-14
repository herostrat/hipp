use super::{
    access::Access,
    matching::{Advertisement, Level, ReadAdvertisement, Scope, Selector},
    profile::{ModelMetadata, ModelSettings},
    register::Register,
    value_format::ValueFormat,
};
use crate::ddcci::{address::Address, capabilities::Capabilities};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

const LAYER_SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Layer {
    #[serde(rename = "$schema")]
    _schema: Option<String>,
    schema_version: u32,
    pub(super) scope: Scope,
    pub(super) model: Option<String>,
    pub(super) fallback_family_id: Option<String>,
    pub(super) read_advertisement: Option<ReadAdvertisement>,
    #[serde(default)]
    pub(super) definitions_require_advertised: bool,
    #[serde(default)]
    pub(super) register_requirements: BTreeMap<Address, Advertisement>,
    pub(super) model_settings: Option<ModelSettings>,
    #[serde(default)]
    pub(super) models: Vec<ModelEntry>,
    #[serde(default)]
    pub(super) registers: Vec<Register>,
    #[serde(default)]
    pub(super) overrides: Vec<RegisterOverride>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ModelEntry {
    #[serde(rename = "match")]
    pub(super) selectors: Vec<Selector>,
    pub(super) metadata: ModelMetadata,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RegisterOverride {
    pub(super) address: Address,
    format: Option<ValueFormat>,
    access: Option<Access>,
    note: Option<String>,
    #[serde(default)]
    excluded_values: BTreeSet<u16>,
}

impl Layer {
    pub(super) fn validate(&self) -> Result<(), String> {
        let scope = &self.scope;
        let standard = scope.level == Level::Standard;
        if standard != scope.rules.is_empty()
            || (standard && scope.extends.is_some())
            || (standard
                && (self.read_advertisement.is_some()
                    || self.definitions_require_advertised
                    || !self.register_requirements.is_empty()))
            || scope.id.trim().is_empty()
            || scope
                .product_line
                .as_ref()
                .is_some_and(|line| scope.level != Level::Family || line.trim().is_empty())
            || self
                .fallback_family_id
                .as_ref()
                .is_some_and(|id| scope.level != Level::Vendor || id.trim().is_empty())
        {
            return Err(format!("invalid layer scope {scope:?}"));
        }
        for rule in &scope.rules {
            rule.validate(scope.level)?;
        }
        for entry in &self.models {
            if standard || entry.selectors.is_empty() || entry.metadata.name.trim().is_empty() {
                return Err("invalid model metadata entry".into());
            }
            for rule in &entry.selectors {
                rule.validate_model_metadata()?;
            }
        }
        if self.model_settings.is_some()
            && (scope.level != Level::Model
                || scope.rules.len() != 1
                || scope.rules[0].display_names.is_none())
        {
            return Err("model_settings require a model layer with exact display names".into());
        }
        if self
            .read_advertisement
            .as_ref()
            .is_some_and(|rule| !rule.is_valid())
        {
            return Err("invalid read advertisement requirement".into());
        }
        if self.schema_version != LAYER_SCHEMA_VERSION {
            return Err(format!(
                "unsupported catalog layer version {}; expected {LAYER_SCHEMA_VERSION}",
                self.schema_version
            ));
        }
        if self
            .model
            .as_ref()
            .is_some_and(|name| name.trim().is_empty())
        {
            return Err("layer model name is empty".into());
        }
        if standard && self.registers.is_empty() {
            return Err("standard layer must define registers".into());
        }
        let mut addresses = BTreeSet::new();
        for register in &self.registers {
            register.validate()?;
            if !addresses.insert(register.address) {
                return Err(format!(
                    "duplicate address {} in {:?}",
                    register.address, self.scope
                ));
            }
        }
        for patch in &self.overrides {
            patch.validate()?;
            if !addresses.insert(patch.address) {
                return Err(format!(
                    "duplicate address {} in {:?}",
                    patch.address, self.scope
                ));
            }
        }
        if self
            .register_requirements
            .keys()
            .any(|address| !addresses.contains(address))
        {
            return Err("advertisement requirement refers to an undefined layer register".into());
        }
        Ok(())
    }

    pub(super) fn definition_matches(&self, address: Address, caps: Option<&Capabilities>) -> bool {
        (!self.definitions_require_advertised
            || caps.is_some_and(|caps| caps.is_advertised(address)))
            && self
                .register_requirements
                .get(&address)
                .is_none_or(|rule| caps.is_some_and(|caps| rule.matches(caps)))
    }
}

impl RegisterOverride {
    fn validate(&self) -> Result<(), String> {
        if let Some(format) = &self.format
            && !format.is_valid(self.address)
        {
            return Err(format!(
                "{}: invalid override value format in layer",
                self.address
            ));
        }
        if let Some(access) = &self.access {
            access.validate(self.address)?;
        }
        Ok(())
    }

    pub(super) fn apply(&self, register: &mut Register) {
        if let Some(format) = &self.format {
            register.format = format.clone();
        }
        if let Some(access) = &self.access {
            register.access = Some(access.clone());
        }
        if let Some(note) = &self.note {
            register.note = Some(note.clone());
        }
        register.excluded_values.extend(&self.excluded_values);
    }
}
