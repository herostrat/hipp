use super::address::Address;
use std::collections::{BTreeMap, BTreeSet};

pub type AdvertisedSubcodes = BTreeMap<u8, Option<BTreeSet<u16>>>;

#[derive(Clone, Debug)]
enum Advertisement {
    Bare,
    Values(BTreeSet<u16>),
    Subcodes(AdvertisedSubcodes),
}

#[derive(Clone, Debug)]
pub struct Capabilities {
    text: String,
    model: Option<String>,
    advertised: BTreeMap<Address, Advertisement>,
    uses_subcodes: bool,
}

impl Capabilities {
    pub(crate) fn parse(
        text: &str,
        selector_registers: &BTreeSet<Address>,
    ) -> Result<Self, String> {
        let text = text.to_ascii_uppercase();
        let mut model = None;
        let mut vcp = None;
        for group in capability_groups(&text) {
            let (name, body) = group?;
            match name {
                "MODEL" if model.is_none() => model = Some(body.trim().to_owned()),
                "VCP" if vcp.is_none() => vcp = Some(body),
                "MODEL" | "VCP" => return Err("duplicate capabilities group".into()),
                _ => {}
            }
        }
        let body = vcp.ok_or("capabilities lack a usable vcp group")?;
        // The group reader already checked that parentheses balance. A nested
        // list opens twice before the next closing parenthesis.
        let uses_subcodes = body
            .split(')')
            .any(|segment| segment.matches('(').nth(1).is_some());
        let packed = uses_subcodes.then(|| {
            body.chars()
                .filter(|character| !character.is_whitespace())
                .collect::<String>()
        });
        let mut advertised = BTreeMap::new();
        for (token, children) in vcp_entries(packed.as_deref().unwrap_or(body))? {
            let address = if uses_subcodes {
                let mut codes = hex_bytes(token)?;
                let last = codes.pop().ok_or("missing VCP code")?;
                for code in codes {
                    advertised
                        .entry(Address::Vcp(code))
                        .or_insert(Advertisement::Bare);
                }
                Address::Vcp(last)
            } else {
                let Ok(address) = token.parse::<Address>() else {
                    continue;
                };
                address
            };
            let entry = advertised.entry(address).or_insert(Advertisement::Bare);
            let Some(children) = children else { continue };
            if !matches!(entry, Advertisement::Bare) {
                continue;
            }
            *entry = if uses_subcodes
                && (children.contains('(') || selector_registers.contains(&address))
            {
                Advertisement::Subcodes(parse_subcodes(children)?)
            } else {
                Advertisement::Values(parse_values(children, uses_subcodes)?)
            };
        }
        if advertised.is_empty() {
            return Err("capabilities lack a usable vcp group".into());
        }
        Ok(Self {
            text,
            model,
            advertised,
            uses_subcodes,
        })
    }

    pub(crate) fn text(&self) -> &str {
        &self.text
    }

    pub(crate) fn model(&self) -> &str {
        self.model.as_deref().unwrap_or_default()
    }

    pub(crate) fn tokens(&self) -> impl Iterator<Item = &str> {
        self.text.split(|c: char| !c.is_ascii_alphanumeric())
    }

    pub fn is_advertised(&self, address: Address) -> bool {
        self.advertised.contains_key(&address)
    }

    pub fn advertised_addresses(&self) -> impl Iterator<Item = Address> + '_ {
        self.advertised.keys().copied()
    }

    pub fn values(&self, address: Address) -> Option<&BTreeSet<u16>> {
        match self.advertised.get(&address)? {
            Advertisement::Values(values) => Some(values),
            _ => None,
        }
    }

    pub fn subcodes(&self, code: u8) -> Option<&AdvertisedSubcodes> {
        match self.advertised.get(&Address::Vcp(code))? {
            Advertisement::Subcodes(subcodes) => Some(subcodes),
            _ => None,
        }
    }

    pub(crate) fn uses_subcodes(&self) -> bool {
        self.uses_subcodes
    }
}

fn hex_bytes(token: &str) -> Result<Vec<u8>, String> {
    if token.is_empty()
        || !token.len().is_multiple_of(2)
        || !token.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(format!("invalid packed hex bytes {token:?}"));
    }
    (0..token.len())
        .step_by(2)
        .map(|index| {
            u8::from_str_radix(&token[index..index + 2], 16).map_err(|err| err.to_string())
        })
        .collect()
}

fn parse_values(body: &str, packed: bool) -> Result<BTreeSet<u16>, String> {
    if packed && !body.is_empty() {
        return Ok(hex_bytes(body)?.into_iter().map(u16::from).collect());
    }
    body.split_whitespace()
        .map(|token| {
            if !matches!(token.len(), 2 | 4) || !token.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(format!("invalid VCP value {token:?}"));
            }
            u16::from_str_radix(token, 16).map_err(|err| err.to_string())
        })
        .collect()
}

fn parse_subcodes(body: &str) -> Result<AdvertisedSubcodes, String> {
    let mut subcodes = BTreeMap::new();
    for (token, children) in vcp_entries(body)? {
        let mut codes = hex_bytes(token)?;
        let last = codes.pop().ok_or("missing VCP subcode")?;
        for code in codes {
            subcodes.entry(code).or_insert(None);
        }
        let values = subcodes.entry(last).or_insert(None);
        if values.is_none()
            && let Some(children) = children
        {
            *values = Some(parse_values(children, true)?);
        }
    }
    Ok(subcodes)
}

fn capability_groups(caps: &str) -> impl Iterator<Item = Result<(&str, &str), String>> {
    let caps = caps.trim();
    let mut remaining = caps
        .strip_prefix('(')
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(caps);
    std::iter::from_fn(move || {
        let head = std::mem::take(&mut remaining).trim();
        if head.is_empty() {
            return None;
        }
        Some((|| {
            let (key, tail) = head.split_once('(').ok_or("invalid capabilities group")?;
            let (body, tail) = split_group(tail)?;
            remaining = tail;
            Ok((key.trim(), body))
        })())
    })
}

fn vcp_entries(body: &str) -> Result<Vec<(&str, Option<&str>)>, String> {
    let mut entries = Vec::new();
    let mut codes = body.trim_start();
    while !codes.is_empty() {
        let end = codes
            .find(|c: char| c.is_ascii_whitespace() || c == '(')
            .unwrap_or(codes.len());
        let (code, tail) = codes.split_at(end);
        if code.is_empty() {
            return Err("missing code before VCP value list".into());
        }
        let tail = tail.trim_start();
        let (values, tail) = match tail.strip_prefix('(') {
            Some(values) => {
                let (values, tail) = split_group(values)?;
                (Some(values), tail)
            }
            None => (None, tail),
        };
        entries.push((code, values));
        codes = tail.trim_start();
    }
    Ok(entries)
}

fn split_group(body: &str) -> Result<(&str, &str), String> {
    let mut depth = 1;
    for (index, byte) in body.bytes().enumerate() {
        match byte {
            b'(' => depth += 1,
            b')' => {
                depth -= 1;
                if depth == 0 {
                    return Ok((&body[..index], &body[index + 1..]));
                }
            }
            _ => {}
        }
    }
    Err("unclosed capabilities group".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advertised_values_do_not_create_register_addresses() {
        let caps =
            Capabilities::parse("(vcp(AA AB AB(00 0103) AABC01(02)))", &BTreeSet::new()).unwrap();
        let extended = Address::Extended([0xAA, 0xBC, 1]);
        assert!(
            caps.advertised_addresses()
                .eq([Address::Vcp(0xAA), Address::Vcp(0xAB), extended])
        );
        assert_eq!(caps.values(Address::Vcp(0xAA)), None);
        assert_eq!(caps.values(Address::Vcp(0xAB)), Some(&[0, 0x0103].into()));
        assert_eq!(caps.values(extended), Some(&[2].into()));
    }

    #[test]
    fn packed_capabilities_use_declared_selectors_for_flat_subcode_lists() {
        let selectors = [Address::Vcp(0xAA), Address::Vcp(0xAB)].into();
        let caps = Capabilities::parse("(vcp(1012 AA(01(0203)04) AB(0506) AC(0708)))", &selectors)
            .unwrap();
        assert!(caps.is_advertised(Address::Vcp(0x10)));
        assert!(caps.is_advertised(Address::Vcp(0x12)));
        assert_eq!(
            caps.subcodes(0xAA),
            Some(&BTreeMap::from([(1, Some([2, 3].into())), (4, None)]))
        );
        assert_eq!(
            caps.subcodes(0xAB),
            Some(&BTreeMap::from([(5, None), (6, None)]))
        );
        assert_eq!(caps.values(Address::Vcp(0xAC)), Some(&[7, 8].into()));
    }

    #[test]
    fn nested_capabilities_parse_without_declared_selectors() {
        let caps = Capabilities::parse("(vcp(AA(01(0203)) AB(0506)))", &BTreeSet::new()).unwrap();
        assert!(caps.is_advertised(Address::Vcp(0xAA)));
        assert_eq!(
            caps.subcodes(0xAA),
            Some(&BTreeMap::from([(1, Some([2, 3].into()))]))
        );
        assert_eq!(caps.values(Address::Vcp(0xAB)), Some(&[5, 6].into()));
    }

    #[test]
    fn malformed_advertisements_are_rejected() {
        for text in ["(vcp(AA) vcp(AB))", "(vcp(AA(0Z)))", "(vcp(AA)", "(vcp())"] {
            assert!(
                Capabilities::parse(text, &BTreeSet::new()).is_err(),
                "{text}"
            );
        }
    }
}
