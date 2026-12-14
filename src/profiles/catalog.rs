use super::{
    layer::Layer,
    matching::Level,
    profile::{ModelSupport, MonitorModel, Profile},
    register::Register,
    value_format::{EnumLabel, ValueFormat, ValuePart},
};
use crate::ddcci::capabilities::Capabilities;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Debug)]
pub struct Catalog {
    layers: Vec<Layer>,
}

impl Catalog {
    pub fn load(directory: &Path) -> Result<Self, String> {
        super::loader::load(directory)
    }

    /// Load the catalog embedded at build time.
    pub fn bundled() -> Result<Self, String> {
        super::loader::load_bundled()
    }

    /// Resolve every applicable firmware variant when its revision is unknown.
    /// Their prohibitions still apply, but their decoders must not be used.
    pub(crate) fn unknown_firmware_profiles(
        &self,
        monitor: &MonitorModel,
        model_name: Option<&str>,
        capabilities: Option<&Capabilities>,
    ) -> Result<Vec<Profile>, String> {
        if monitor.firmware != "unknown" {
            return Ok(Vec::new());
        }
        self.firmware_versions(monitor)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .map(|firmware| {
                let mut variant = monitor.clone();
                variant.firmware = firmware.into();
                self.resolve_with_capabilities(&variant, model_name, capabilities)
            })
            .collect()
    }

    pub fn firmware_versions<'a>(
        &'a self,
        monitor: &'a MonitorModel,
    ) -> impl Iterator<Item = &'a str> {
        self.layers
            .iter()
            .filter(|layer| layer.scope.level == Level::Firmware)
            .flat_map(|layer| &layer.scope.rules)
            .filter(move |rule| {
                rule.mfg.as_ref() == Some(&monitor.manufacturer)
                    && rule.product_code == Some(monitor.product_code)
            })
            .filter_map(|rule| rule.firmware.as_deref())
    }

    /// Load layers in any order. Each exact selector may occur only once.
    pub fn parse<'a>(documents: impl IntoIterator<Item = &'a str>) -> Result<Self, String> {
        Self::parse_named(
            documents
                .into_iter()
                .enumerate()
                .map(|(index, text)| (format!("layer {}", index + 1), text)),
        )
    }

    pub(super) fn parse_named(
        documents: impl IntoIterator<Item = (String, impl AsRef<str>)>,
    ) -> Result<Self, String> {
        let mut layers = Vec::new();
        let mut ids = BTreeMap::new();
        for (source, document) in documents {
            let layer: Layer = serde_json::from_str(document.as_ref())
                .map_err(|error| format!("{source}: {error}"))?;
            layer
                .validate()
                .map_err(|error| format!("{source}: {error}"))?;
            let id = &layer.scope.id;
            if ids.insert(id.clone(), layers.len()).is_some() {
                return Err(format!("{source}: duplicate layer ID {id}"));
            }
            if layers.iter().any(|previous: &Layer| {
                previous.scope.level == layer.scope.level
                    && previous.scope.extends == layer.scope.extends
                    && previous.scope.rules == layer.scope.rules
            }) {
                return Err(format!("{source}: duplicate layer selector for {id}"));
            }
            layers.push(layer);
        }
        if !layers
            .iter()
            .any(|layer| layer.scope.level == Level::Standard)
        {
            return Err("catalog requires a standard layer".into());
        }
        for layer in &layers {
            let mut parent = layer.scope.extends.as_ref();
            let mut visited = BTreeSet::new();
            while let Some(id) = parent {
                let ancestor = ids
                    .get(id)
                    .map(|&index| &layers[index].scope)
                    .ok_or_else(|| format!("{}: unknown parent layer {id}", layer.scope.id))?;
                if ancestor.level != layer.scope.level || !visited.insert(id) {
                    return Err(format!(
                        "{}: invalid inheritance at layer {id}",
                        layer.scope.id
                    ));
                }
                parent = ancestor.extends.as_ref();
            }
        }
        Ok(Self { layers })
    }

    pub fn needs_capabilities(&self, monitor: &MonitorModel, name: Option<&str>) -> bool {
        let name = normalized_name(name);
        self.layers.iter().any(|layer| {
            layer.scope.rules.iter().any(|rule| {
                rule.matches_identity(monitor, name)
                    && (rule.needs_capabilities()
                        || layer.definitions_require_advertised
                        || !layer.register_requirements.is_empty()
                        || layer.read_advertisement.is_some())
            })
        })
    }

    pub fn parse_capabilities(
        &self,
        monitor: &MonitorModel,
        name: Option<&str>,
        text: &str,
    ) -> Result<Capabilities, String> {
        monitor.validate()?;
        let name = normalized_name(name);
        let layers = self.select_layers(monitor, name, None)?;
        let selector_registers = layers
            .iter()
            .flat_map(|layer| &layer.registers)
            .filter(|register| {
                register
                    .access
                    .as_ref()
                    .is_some_and(|access| !access.selectors.is_empty())
            })
            .map(|register| register.address)
            .collect();
        Capabilities::parse(text, &selector_registers)
    }

    fn select_layers(
        &self,
        monitor: &MonitorModel,
        model_name: Option<&str>,
        capabilities: Option<&Capabilities>,
    ) -> Result<Vec<&Layer>, String> {
        let mut selected = Vec::new();
        let mut family = None;
        for level in Level::ORDER {
            let mut parent = None;
            loop {
                let mut matches = self.layers.iter().filter(|layer| {
                    layer.scope.level == level
                        && layer.scope.extends.as_deref() == parent
                        && (level == Level::Standard
                            || layer.scope.rules.iter().any(|rule| {
                                rule.matches(monitor, model_name, capabilities, family)
                            }))
                });
                let Some(layer) = matches.next() else { break };
                if let Some(other) = matches.next() {
                    return Err(format!(
                        "ambiguous catalog layers {:?} and {:?} for {} {:04X} (FW {})",
                        layer.scope.id,
                        other.scope.id,
                        monitor.manufacturer,
                        monitor.product_code,
                        monitor.firmware
                    ));
                }
                selected.push(layer);
                parent = Some(layer.scope.id.as_str());
                match level {
                    Level::Vendor if layer.fallback_family_id.is_some() => {
                        family = layer.fallback_family_id.as_deref();
                    }
                    Level::Family => family = parent,
                    _ => {}
                }
            }
        }
        Ok(selected)
    }

    pub fn resolve(&self, monitor: &MonitorModel) -> Result<Profile, String> {
        self.resolve_with_model_name(monitor, None)
    }

    pub fn resolve_with_model_name(
        &self,
        monitor: &MonitorModel,
        model_name: Option<&str>,
    ) -> Result<Profile, String> {
        self.resolve_with_capabilities(monitor, model_name, None)
    }

    pub fn resolve_with_capabilities(
        &self,
        monitor: &MonitorModel,
        model_name: Option<&str>,
        capabilities: Option<&Capabilities>,
    ) -> Result<Profile, String> {
        monitor.validate()?;
        let mut registers = BTreeMap::new();
        let model_name = normalized_name(model_name);
        let mut model = model_name
            .map(str::to_owned)
            .unwrap_or_else(|| format!("{} {:04X}", monitor.manufacturer, monitor.product_code));
        let mut family_id = None;
        let mut product_line = None;
        let mut product_line_rules = Vec::new();
        let mut layer_ids = Vec::new();
        let mut read_advertisement = Vec::new();
        let mut model_support = None;
        let mut model_metadata = None;
        for layer in self.select_layers(monitor, model_name, capabilities)? {
            layer_ids.push(layer.scope.id.clone());
            if layer.scope.level == Level::Family {
                family_id = Some(layer.scope.id.clone());
            }
            if let Some(id) = &layer.fallback_family_id {
                family_id = Some(id.clone());
            }
            if let Some(line) = &layer.scope.product_line {
                product_line = Some(line.clone());
                product_line_rules.clone_from(&layer.scope.rules);
            }
            if let Some(requirement) = &layer.read_advertisement {
                read_advertisement.push(requirement.clone());
            }
            if let Some(name) = &layer.model {
                model.clone_from(name);
            }
            for entry in &layer.models {
                if entry
                    .selectors
                    .iter()
                    .any(|rule| rule.matches_identity(monitor, model_name))
                {
                    if model_metadata.is_some() {
                        return Err(format!("ambiguous model metadata in {}", layer.scope.id));
                    }
                    model.clone_from(&entry.metadata.name);
                    model_metadata = Some(entry.metadata.clone());
                }
            }
            for definition in &layer.registers {
                if layer.definition_matches(definition.address, capabilities) {
                    registers.insert(definition.address, definition.clone());
                }
            }
            for patch in &layer.overrides {
                if !layer.definition_matches(patch.address, capabilities) {
                    continue;
                }
                let register = registers.get_mut(&patch.address).ok_or_else(|| {
                    format!(
                        "override for undefined address {} in {:?}",
                        patch.address, layer.scope
                    )
                })?;
                patch.apply(register);
                register.validate()?;
            }
            if let Some(settings) = &layer.model_settings {
                let display = layer
                    .scope
                    .rules
                    .first()
                    .ok_or("model settings lack exact display names")?
                    .display_names
                    .as_ref()
                    .ok_or("model settings lack exact display names")?;
                let address = settings.picture_mode_register;
                let register = registers
                    .get_mut(&address)
                    .ok_or_else(|| format!("{address}: missing model picture-mode register"))?;
                register.format = ValueFormat::Enum {
                    labels: settings
                        .picture_modes
                        .iter()
                        .map(|mode| EnumLabel {
                            value: mode.value,
                            label: mode.label.clone(),
                            measurement: None,
                        })
                        .collect(),
                    part: ValuePart::Whole,
                    fallback: None,
                };
                model_support = Some(ModelSupport {
                    brand: display.brand.clone(),
                    names: display.names.clone(),
                    settings: settings.clone(),
                });
            }
        }
        registers.values_mut().for_each(Register::finalize_access);
        let profile = Profile {
            model,
            monitor: monitor.clone(),
            product_line,
            product_line_rules,
            family_id,
            layer_ids,
            read_advertisement,
            model_support,
            model_metadata,
            registers: registers.into_values().collect(),
        };
        profile.validate_model_support()?;
        Ok(profile)
    }
}

fn normalized_name(name: Option<&str>) -> Option<&str> {
    name.map(str::trim).filter(|name| !name.is_empty())
}
