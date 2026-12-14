use crate::ddcci::address::Address;
use crate::ddcci::capabilities::Capabilities;
use crate::profiles::profile::{MonitorModel, matches_display_name};
use regex::Regex;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Level {
    Standard,
    Vendor,
    Family,
    Model,
    Firmware,
}

impl Level {
    pub(crate) const ORDER: [Self; 5] = [
        Self::Standard,
        Self::Vendor,
        Self::Family,
        Self::Model,
        Self::Firmware,
    ];
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Scope {
    pub(crate) level: Level,
    pub(crate) id: String,
    pub(crate) extends: Option<String>,
    pub(crate) product_line: Option<String>,
    #[serde(rename = "match", default)]
    pub(crate) rules: Vec<Selector>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct DisplayNames {
    pub(crate) brand: String,
    pub(crate) names: BTreeSet<String>,
}

#[derive(Clone, Debug)]
struct Pattern(Regex);

impl<'de> Deserialize<'de> for Pattern {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let pattern = String::deserialize(deserializer)?;
        Regex::new(&pattern).map(Self).map_err(D::Error::custom)
    }
}

impl Serialize for Pattern {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.0.as_str())
    }
}

impl PartialEq for Pattern {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_str() == other.0.as_str()
    }
}

impl Eq for Pattern {}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
struct UniqueToken {
    pattern: Pattern,
    #[serde(skip_serializing_if = "Option::is_none")]
    equals: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Selector {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) mfg: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) product_code: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) firmware: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) display_names: Option<DisplayNames>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_name_pattern: Option<Pattern>,
    #[serde(skip_serializing_if = "Option::is_none")]
    model_name_excludes: Option<Pattern>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    family_ids: BTreeSet<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    capabilities_pattern: Option<Pattern>,
    #[serde(skip_serializing_if = "Option::is_none")]
    capabilities_exclude: Option<Pattern>,
    #[serde(skip_serializing_if = "Option::is_none")]
    capabilities_model_pattern: Option<Pattern>,
    #[serde(skip_serializing_if = "Option::is_none")]
    uses_vcp_subcodes: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    capability_token: Option<UniqueToken>,
    #[serde(skip_serializing_if = "BTreeSet::is_empty")]
    advertised_all: BTreeSet<Address>,
}

impl Selector {
    pub(crate) fn matches_identity(
        &self,
        monitor: &MonitorModel,
        model_name: Option<&str>,
    ) -> bool {
        self.mfg
            .as_ref()
            .is_none_or(|mfg| mfg == &monitor.manufacturer)
            && self
                .product_code
                .is_none_or(|code| code == monitor.product_code)
            && self.display_names.as_ref().is_none_or(|display| {
                matches_display_name(&display.brand, &display.names, model_name)
            })
            && self
                .model_name_pattern
                .as_ref()
                .is_none_or(|pattern| model_name.is_some_and(|name| pattern.0.is_match(name)))
            && self
                .model_name_excludes
                .as_ref()
                .is_none_or(|pattern| model_name.is_some_and(|name| !pattern.0.is_match(name)))
    }

    pub(crate) fn needs_capabilities(&self) -> bool {
        self.capabilities_pattern.is_some()
            || self.capabilities_exclude.is_some()
            || self.capabilities_model_pattern.is_some()
            || self.uses_vcp_subcodes.is_some()
            || self.capability_token.is_some()
            || !self.advertised_all.is_empty()
    }

    pub(crate) fn validate_model_metadata(&self) -> Result<(), String> {
        self.validate(Level::Model)?;
        if self.needs_capabilities() || !self.family_ids.is_empty() {
            return Err("model metadata selectors must use EDID identity only".into());
        }
        Ok(())
    }

    pub(crate) fn matches(
        &self,
        monitor: &MonitorModel,
        name: Option<&str>,
        caps: Option<&Capabilities>,
        family: Option<&str>,
    ) -> bool {
        self.matches_identity(monitor, name)
            && self
                .firmware
                .as_ref()
                .is_none_or(|version| version == &monitor.firmware)
            && (self.family_ids.is_empty() || family.is_some_and(|id| self.family_ids.contains(id)))
            && (!self.needs_capabilities()
                || caps.is_some_and(|caps| self.matches_capabilities(caps)))
    }

    fn matches_capabilities(&self, caps: &Capabilities) -> bool {
        self.capabilities_pattern
            .as_ref()
            .is_none_or(|p| p.0.is_match(caps.text()))
            && self
                .capabilities_exclude
                .as_ref()
                .is_none_or(|p| !p.0.is_match(caps.text()))
            && self
                .capabilities_model_pattern
                .as_ref()
                .is_none_or(|p| p.0.is_match(caps.model()))
            && self
                .uses_vcp_subcodes
                .is_none_or(|expected| expected == caps.uses_subcodes())
            && self
                .advertised_all
                .iter()
                .all(|&address| caps.is_advertised(address))
            && self.capability_token.as_ref().is_none_or(|rule| {
                let mut tokens = caps.tokens().filter(|token| rule.pattern.0.is_match(token));
                let first = tokens.next();
                rule.equals
                    .as_deref()
                    .is_none_or(|expected| first == Some(expected))
                    && tokens.all(|token| Some(token) == first)
            })
    }

    pub(crate) fn validate(&self, level: Level) -> Result<(), String> {
        let invalid = self == &Self::default()
            || self.mfg.as_ref().is_some_and(|mfg| {
                mfg.len() != 3 || !mfg.bytes().all(|byte| byte.is_ascii_uppercase())
            })
            || self.display_names.as_ref().is_some_and(|display| {
                display.brand.split_whitespace().count() != 1
                    || display.names.is_empty()
                    || display
                        .names
                        .iter()
                        .any(|name| name.split_whitespace().count() != 1)
            })
            || self
                .firmware
                .as_ref()
                .is_some_and(|value| value.trim().is_empty())
            || (level == Level::Vendor && self.mfg.is_none())
            || (level == Level::Firmware
                && (self.mfg.is_none() || self.product_code.is_none() || self.firmware.is_none()))
            || (level != Level::Firmware && self.firmware.is_some())
            || (!self.family_ids.is_empty() && !matches!(level, Level::Model | Level::Firmware))
            || self.capability_token.as_ref().is_some_and(|token| {
                token
                    .equals
                    .as_ref()
                    .is_some_and(|expected| !token.pattern.0.is_match(expected))
            });
        if invalid {
            return Err(format!("invalid {level:?} layer selector {self:?}"));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct ReadAdvertisement {
    all: bool,
    ranges: Vec<[u8; 2]>,
}

impl ReadAdvertisement {
    pub(crate) fn requires(&self, address: Address) -> bool {
        self.all
            || matches!(address, Address::Vcp(code) if self.ranges.iter().any(|[lo, hi]| (*lo..=*hi).contains(&code)))
    }

    pub(crate) fn is_valid(&self) -> bool {
        (self.all || !self.ranges.is_empty()) && self.ranges.iter().all(|[lo, hi]| lo <= hi)
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub(crate) struct Advertisement {
    all: BTreeSet<Address>,
    any: BTreeSet<Address>,
}

impl Advertisement {
    pub(crate) fn matches(&self, caps: &Capabilities) -> bool {
        self.all.iter().all(|&address| caps.is_advertised(address))
            && (self.any.is_empty() || self.any.iter().any(|&address| caps.is_advertised(address)))
    }
}
