use super::measurement::{Measurement, NumericFormat};
use crate::ddcci::{address::Address, frames::VcpBytes};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ValueFormat {
    #[default]
    Raw,
    Hex,
    Continuous,
    Version,
    Numeric(NumericFormat),
    Enum {
        labels: Vec<EnumLabel>,
        #[serde(default, skip_serializing_if = "ValuePart::is_whole")]
        part: ValuePart,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fallback: Option<String>,
    },
    PackedBytes {
        low: ByteField,
        high: ByteField,
    },
    BitFields {
        fields: Vec<BitField>,
    },
    Flags {
        labels: Vec<EnumLabel>,
        empty: String,
    },
    Selected {
        #[serde(default, skip_serializing_if = "ReplyField::is_current")]
        selector: ReplyField,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        register: Option<Address>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mask: Option<std::num::NonZeroU16>,
        cases: Vec<FormatCase>,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        fallback: Option<Box<ValueFormat>>,
    },
    Ranges {
        ranges: Vec<[u16; 2]>,
        label: String,
    },
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FormatCase {
    pub value: MatchValue,
    pub format: ValueFormat,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplyField {
    #[default]
    Current,
    Maximum,
}

impl ReplyField {
    fn is_current(&self) -> bool {
        *self == Self::Current
    }

    fn read(self, bytes: VcpBytes) -> u16 {
        match self {
            Self::Current => bytes.current(),
            Self::Maximum => bytes.reported_max(),
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize)]
#[serde(untagged)]
pub enum MatchValue {
    Exact(u16),
    Range([u16; 2]),
}

impl MatchValue {
    fn bounds(self) -> [u16; 2] {
        match self {
            Self::Exact(value) => [value, value],
            Self::Range(bounds) => bounds,
        }
    }
}

impl ValueFormat {
    pub(crate) fn context_register(&self) -> Option<Address> {
        match self {
            Self::Selected { register, .. } => *register,
            _ => None,
        }
    }

    pub(super) fn is_valid(&self, address: Address) -> bool {
        match self {
            Self::Enum {
                labels,
                part,
                fallback,
            } => {
                let max = if part.is_whole() {
                    u16::MAX
                } else {
                    u8::MAX.into()
                };
                !labels.is_empty()
                    && valid_labels(labels, max)
                    && fallback
                        .as_ref()
                        .is_none_or(|label| !label.trim().is_empty())
            }
            Self::PackedBytes { low, high } => [low, high]
                .iter()
                .all(|field| field.is_valid(u8::MAX.into())),
            Self::BitFields { fields } => {
                !fields.is_empty()
                    && fields.iter().all(|item| {
                        let mask = item.mask.get();
                        item.field.is_valid(mask >> mask.trailing_zeros())
                    })
            }
            Self::Flags { labels, empty } => {
                !labels.is_empty()
                    && !empty.trim().is_empty()
                    && valid_labels(labels, u16::MAX)
                    && labels.iter().all(|label| label.value.is_power_of_two())
            }
            Self::Selected {
                register,
                mask,
                cases,
                fallback,
                ..
            } => {
                let mask = mask.map_or(u16::MAX, std::num::NonZeroU16::get);
                let mut ranges: Vec<_> = cases.iter().map(|case| case.value.bounds()).collect();
                ranges.sort_unstable();
                let valid_format = |format: &Self| {
                    matches!(
                        format,
                        Self::Enum { .. } | Self::BitFields { .. } | Self::Numeric(_) | Self::Raw
                    ) && format.is_valid(address)
                };
                register.is_none_or(|selector| {
                    matches!(selector, Address::Vcp(_)) && selector != address
                }) && !cases.is_empty()
                    && ranges
                        .iter()
                        .all(|&[low, high]| low <= high && ((low | high) & !mask) == 0)
                    && ranges.windows(2).all(|pair| pair[0][1] < pair[1][0])
                    && cases.iter().all(|case| valid_format(&case.format))
                    && fallback.as_deref().is_none_or(valid_format)
            }
            Self::Ranges { ranges, label } => {
                !label.trim().is_empty()
                    && !ranges.is_empty()
                    && ranges.iter().all(|[low, high]| low <= high)
            }
            Self::Numeric(format) => format.is_valid(),
            Self::Raw | Self::Hex | Self::Continuous | Self::Version => true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValuePart {
    #[default]
    Whole,
    LowByte,
    HighByte,
    HighByteOrPlain,
}

impl ValuePart {
    pub(crate) fn is_whole(&self) -> bool {
        *self == Self::Whole
    }

    pub(crate) fn select(self, value: u16) -> u16 {
        let [high, low] = value.to_be_bytes();
        match self {
            Self::Whole => value,
            Self::LowByte => low.into(),
            Self::HighByte => high.into(),
            Self::HighByteOrPlain if high != 0 => high.into(),
            Self::HighByteOrPlain => low.into(),
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ByteField {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub documented_range: Option<[u8; 2]>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<EnumLabel>,
}

impl ByteField {
    fn interpret(&self, value: u16) -> String {
        let value = if self.labels.is_empty() {
            match &self.unit {
                Some(unit) => format!("{value} {unit}"),
                None => value.to_string(),
            }
        } else {
            enum_text(&self.labels, value, None)
        };
        format!("{}: {value}", self.name)
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BitField {
    pub mask: std::num::NonZeroU16,
    pub field: ByteField,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EnumLabel {
    pub value: u16,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measurement: Option<Measurement>,
}

fn enum_text(labels: &[EnumLabel], value: u16, fallback: Option<&str>) -> String {
    labels
        .iter()
        .find(|entry| entry.value == value)
        .map(|entry| entry.label.clone())
        .or_else(|| fallback.map(str::to_owned))
        .unwrap_or_else(|| format!("Unknown (0x{value:04X})"))
}

fn valid_labels(labels: &[EnumLabel], max: u16) -> bool {
    let mut values = BTreeSet::new();
    labels.iter().all(|entry| {
        entry.value <= max && !entry.label.trim().is_empty() && values.insert(entry.value)
    })
}

impl ByteField {
    fn is_valid(&self, max: u16) -> bool {
        !self.name.trim().is_empty()
            && valid_labels(&self.labels, max)
            && !self
                .unit
                .as_ref()
                .is_some_and(|unit| unit.trim().is_empty())
            && self
                .documented_range
                .is_none_or(|[lo, hi]| lo <= hi && u16::from(hi) <= max)
    }
}

impl ValueFormat {
    pub(super) fn interpret(
        &self,
        bytes: VcpBytes,
        context: Option<(Address, VcpBytes)>,
    ) -> Option<String> {
        let value = bytes.current();
        match self {
            Self::Raw => None,
            Self::Hex => Some(format!("0x{value:04X}")),
            Self::Version => {
                let [major, minor] = value.to_be_bytes();
                Some(format!("{major}.{minor}"))
            }
            Self::Numeric(format) => format.measure(bytes).map(|reading| reading.to_string()),
            Self::Continuous => Some(format!("{value} / {}", bytes.reported_max())),
            Self::Enum {
                labels,
                part,
                fallback,
            } => Some(enum_text(labels, part.select(value), fallback.as_deref())),
            Self::PackedBytes { low, high } => {
                let [sh, sl] = value.to_be_bytes();
                Some(format!(
                    "{}, {}",
                    low.interpret(sl.into()),
                    high.interpret(sh.into())
                ))
            }
            Self::BitFields { fields } => Some(
                fields
                    .iter()
                    .map(|item| {
                        let mask = item.mask.get();
                        item.field
                            .interpret((value & mask) >> mask.trailing_zeros())
                    })
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            Self::Flags { labels, empty } => {
                if value == 0 {
                    return Some(empty.clone());
                }
                let mut active = Vec::new();
                let mut remaining = value;
                for label in labels {
                    if value & label.value != 0 {
                        active.push(label.label.clone());
                        remaining &= !label.value;
                    }
                }
                if remaining != 0 {
                    active.push(format!("Unknown flags 0x{remaining:04X}"));
                }
                Some(active.join(", "))
            }
            Self::Selected {
                selector,
                register,
                mask,
                cases,
                fallback,
            } => {
                let source = match register {
                    Some(register) => context.filter(|(address, _)| address == register)?.1,
                    None => bytes,
                };
                let mask = mask.map_or(u16::MAX, std::num::NonZeroU16::get);
                let selection_value = selector.read(source) & mask;
                let selected = cases
                    .iter()
                    .find(|case| {
                        let [low, high] = case.value.bounds();
                        (low..=high).contains(&selection_value)
                    })
                    .map(|case| &case.format)
                    .or(fallback.as_deref())?;
                selected.interpret(bytes, None)
            }
            Self::Ranges { ranges, label } => Some(
                if ranges.iter().any(|[lo, hi]| (*lo..=*hi).contains(&value)) {
                    label.clone()
                } else {
                    format!("Unknown (0x{value:04X})")
                },
            ),
        }
    }
}
