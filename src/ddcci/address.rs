use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum Address {
    Vcp(u8),
    Extended([u8; 3]),
}

impl FromStr for Address {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        if !matches!(text.len(), 2 | 6) || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(format!(
                "invalid VCP address {text:?}: expected 2 or 6 hex digits"
            ));
        }
        let value = u32::from_str_radix(text, 16).map_err(|error| error.to_string())?;
        let [_, first, second, third] = value.to_be_bytes();
        if text.len() == 2 {
            Ok(Self::Vcp(third))
        } else {
            Ok(Self::Extended([first, second, third]))
        }
    }
}

impl TryFrom<String> for Address {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        value.parse()
    }
}

impl From<Address> for String {
    fn from(value: Address) -> Self {
        value.to_string()
    }
}

impl fmt::Display for Address {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vcp(code) => write!(out, "{code:02X}"),
            Self::Extended([code, page, item]) => write!(out, "{code:02X}{page:02X}{item:02X}"),
        }
    }
}
