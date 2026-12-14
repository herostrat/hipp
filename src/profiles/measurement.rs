use crate::ddcci::frames::VcpBytes;
use crate::profiles::value_format::ValuePart;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::num::NonZeroU32;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NumericFormat {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "ValuePart::is_whole")]
    pub part: ValuePart,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub include_ml: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<Scale>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<i32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub valid_raw: Vec<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scale_by_reported_max: Vec<ConditionalScale>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unavailable_bytes: Vec<[u8; 4]>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Scale {
    pub numerator: NonZeroU32,
    pub denominator: NonZeroU32,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ConditionalScale {
    pub reported_max: [u16; 2],
    pub scale: Scale,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Measurement {
    pub value: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
}

impl fmt::Display for Measurement {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "{}", self.value)?;
        if let Some(unit) = &self.unit {
            write!(out, " {unit}")?;
        }
        Ok(())
    }
}

impl NumericFormat {
    pub(crate) fn is_valid(&self) -> bool {
        let mut ranges: Vec<_> = self
            .scale_by_reported_max
            .iter()
            .map(|rule| rule.reported_max)
            .collect();
        ranges.sort_unstable();
        let max_raw = if self.include_ml {
            0xff_ffff
        } else if self.part.is_whole() {
            u32::from(u16::MAX)
        } else {
            u32::from(u8::MAX)
        };
        !self
            .unit
            .as_ref()
            .is_some_and(|unit| unit.trim().is_empty())
            && (!self.include_ml || self.part.is_whole())
            && ranges.iter().all(|[low, high]| low <= high)
            && ranges.windows(2).all(|pair| pair[0][1] < pair[1][0])
            && self.valid_raw.iter().all(|&raw| raw <= max_raw)
    }

    pub fn measure(&self, bytes: VcpBytes) -> Option<Measurement> {
        if self
            .unavailable_bytes
            .contains(&[bytes.mh, bytes.ml, bytes.sh, bytes.sl])
        {
            return None;
        }
        let max = bytes.reported_max();
        let scale = self
            .scale_by_reported_max
            .iter()
            .find(|rule| {
                let [low, high] = rule.reported_max;
                (low..=high).contains(&max)
            })
            .map(|rule| rule.scale)
            .or(self.scale);
        let raw = if self.include_ml {
            u32::from_be_bytes([0, bytes.ml, bytes.sh, bytes.sl])
        } else {
            u32::from(self.part.select(bytes.current()))
        };
        self.scaled(raw, scale)
    }

    fn scaled(&self, raw: u32, scale: Option<Scale>) -> Option<Measurement> {
        if !self.valid_raw.is_empty() && !self.valid_raw.contains(&raw) {
            return None;
        }
        let value = f64::from(raw);
        Some(Measurement {
            value: scale.map_or(value, |scale| {
                value * f64::from(scale.numerator.get()) / f64::from(scale.denominator.get())
            }) + f64::from(self.offset.unwrap_or_default()),
            unit: self.unit.clone(),
        })
    }
}
