use super::address::Address;
use serde::{Deserialize, Serialize};
use std::fmt;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
pub struct VcpBytes {
    pub mh: u8,
    pub ml: u8,
    pub sh: u8,
    pub sl: u8,
}

impl VcpBytes {
    pub fn from_bytes([mh, ml, sh, sl]: [u8; 4]) -> Self {
        Self { mh, ml, sh, sl }
    }

    pub fn current(self) -> u16 {
        u16::from_be_bytes([self.sh, self.sl])
    }

    pub fn reported_max(self) -> u16 {
        u16::from_be_bytes([self.mh, self.ml])
    }
}

impl fmt::Display for VcpBytes {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            out,
            "{:02X} {:02X} {:02X} {:02X}",
            self.mh, self.ml, self.sh, self.sl
        )
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Reply {
    pub result_code: u8,
    pub reply_tag: u8,
    pub item_echoed: Option<bool>,
    pub bytes: VcpBytes,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ReplyQuality {
    Supported,
    Unsupported,
    Uncorrelated,
}

impl Reply {
    pub(crate) fn quality(&self) -> ReplyQuality {
        if self.result_code != 0 {
            ReplyQuality::Unsupported
        } else if self.item_echoed == Some(false) {
            ReplyQuality::Uncorrelated
        } else {
            ReplyQuality::Supported
        }
    }
}
#[derive(Debug)]
pub enum ReplyError {
    Invalid(String),
    NullReply,
    ItemMismatch { expected: u8, received: u8 },
}

impl From<String> for ReplyError {
    fn from(error: String) -> Self {
        Self::Invalid(error)
    }
}

impl From<&str> for ReplyError {
    fn from(error: &str) -> Self {
        Self::Invalid(error.into())
    }
}

impl fmt::Display for ReplyError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(error) => out.write_str(error),
            Self::NullReply => out.write_str("DDC/CI null reply"),
            Self::ItemMismatch { expected, received } => {
                write!(
                    out,
                    "reply item 0x{received:02X} does not match 0x{expected:02X}"
                )
            }
        }
    }
}

impl std::error::Error for ReplyError {}

/// Decode a non-table Get VCP reply. The second byte of an extended request's
/// address is not present in the reply and cannot be verified here.
pub fn decode_reply(
    address: Address,
    raw: &[u8],
    allow_zero_item: bool,
) -> Result<Reply, ReplyError> {
    let [0x02, result_code, code, tag, mh, ml, sh, sl] = reply_payload(raw)? else {
        return Err(ReplyError::Invalid(
            "unexpected Get VCP reply payload".into(),
        ));
    };
    if *result_code > 1 {
        return Err(format!("unexpected Get VCP result code 0x{result_code:02X}").into());
    }
    let item_echoed = match address {
        Address::Vcp(expected) if *code == expected => None,
        Address::Extended([expected, _, item]) if *code == expected => {
            if *tag != item && !(*tag == 0 && allow_zero_item) {
                return Err(ReplyError::ItemMismatch {
                    expected: item,
                    received: *tag,
                });
            }
            // A zero tag does not prove correlation when a nonzero item is omitted.
            Some(*tag == item && !(*tag == 0 && allow_zero_item && item != 0))
        }
        _ => {
            return Err(format!("reply opcode 0x{code:02X} does not match {address}").into());
        }
    };
    Ok(Reply {
        result_code: *result_code,
        reply_tag: *tag,
        item_echoed,
        bytes: VcpBytes::from_bytes([*mh, *ml, *sh, *sl]),
    })
}

fn reply_payload(raw: &[u8]) -> Result<&[u8], ReplyError> {
    // Tolerate a duplicated source byte; framing and checksum checks still apply.
    let raw = if raw.starts_with(&[0x6E, 0x6E]) {
        &raw[1..]
    } else {
        raw
    };
    let [0x6E, size, ..] = raw else {
        return Err("invalid DDC/CI reply header".into());
    };
    if size & 0x80 == 0 {
        return Err("missing DDC/CI response length flag".into());
    }
    let end = 2 + usize::from(size & 0x7F);
    let expected = *raw.get(end).ok_or("truncated DDC/CI reply")?;
    if raw[..end].iter().fold(0x50, |sum, byte| sum ^ byte) != expected {
        return Err("invalid DDC/CI reply checksum".into());
    }
    if end == 2 {
        return Err(ReplyError::NullReply);
    }
    // Discard padding beyond the checksummed message.
    Ok(&raw[2..end])
}

#[cfg(target_os = "linux")]
pub(crate) enum ReadRequest {
    Vcp(Address),
    Capabilities(u16),
}

#[cfg(target_os = "linux")]
impl ReadRequest {
    pub(crate) fn frame(self) -> Vec<u8> {
        let payload = match self {
            Self::Vcp(Address::Vcp(code)) => vec![0x01, code],
            Self::Vcp(Address::Extended([code, page, item])) => vec![0x01, code, page, item],
            Self::Capabilities(offset) => {
                let [hi, lo] = offset.to_be_bytes();
                vec![0xF3, hi, lo]
            }
        };
        let mut frame = vec![0x51, 0x80 | payload.len() as u8];
        frame.extend(payload);
        frame.push(frame.iter().fold(0x6E, |sum, byte| sum ^ byte));
        frame
    }
}

#[cfg(target_os = "linux")]
pub(crate) fn capabilities_fragment(offset: u16, raw: &[u8]) -> Result<&[u8], String> {
    let [0xE3, hi, lo, data @ ..] = reply_payload(raw).map_err(|error| error.to_string())? else {
        return Err("unexpected capabilities reply payload".into());
    };
    let actual = u16::from_be_bytes([*hi, *lo]);
    if actual != offset {
        return Err(format!(
            "capabilities offset {actual} does not match request {offset}"
        ));
    }
    Ok(data)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    #[test]
    fn read_requests_use_the_correct_opcodes_lengths_and_checksums() {
        assert_eq!(
            ReadRequest::Vcp(Address::Vcp(0x10)).frame(),
            [0x51, 0x82, 0x01, 0x10, 0xAC]
        );
        assert_eq!(
            ReadRequest::Vcp(Address::Extended([0xF8, 0xE1, 0x51])).frame(),
            [0x51, 0x84, 0x01, 0xF8, 0xE1, 0x51, 0xF2],
        );
        assert_eq!(
            ReadRequest::Capabilities(0).frame(),
            [0x51, 0x83, 0xF3, 0, 0, 0x4F]
        );
    }

    #[test]
    fn capabilities_reject_stale_offsets_and_check_checksum_before_using_data() {
        let frame = [0x6E, 0x84, 0xE3, 0, 0x19, b'(', 0x68];
        assert_eq!(capabilities_fragment(25, &frame).unwrap(), b"(");
        assert!(
            capabilities_fragment(26, &frame)
                .unwrap_err()
                .contains("offset")
        );
        let mut bad_frame = frame;
        bad_frame[5] = b')';
        assert!(
            capabilities_fragment(25, &bad_frame)
                .unwrap_err()
                .contains("checksum")
        );
        assert!(
            capabilities_fragment(0, &[0x6E, 0x80, 0xBE])
                .unwrap_err()
                .contains("null")
        );
    }

    #[test]
    fn duplicated_source_byte_does_not_skip_checks() {
        let address = Address::Vcp(0x10);
        let mut frame = [0x6E, 0x6E, 0x88, 0x02, 0, 0x10, 0, 0, 100, 0, 80, 0x90];
        assert!(decode_reply(address, &frame, false).is_ok());
        assert!(decode_reply(Address::Vcp(0x12), &frame, false).is_err());
        frame[11] ^= 1;
        assert!(
            decode_reply(address, &frame, false)
                .unwrap_err()
                .to_string()
                .contains("checksum")
        );
    }

    #[test]
    fn extended_replies_require_a_matching_tag_unless_zero_is_explicitly_allowed() {
        let address = Address::Extended([0xA1, 0xB2, 0xC3]);
        let mut frame = [0x6E, 0x88, 0x02, 0, 0xA1, 0, 0, 0, 0, 0, 0x15];
        assert!(matches!(
            decode_reply(address, &frame, false),
            Err(ReplyError::ItemMismatch { received: 0, .. })
        ));
        assert_eq!(
            decode_reply(address, &frame, true).unwrap().item_echoed,
            Some(false)
        );

        frame[5] = 0xC4;
        frame[10] ^= 0xC4;
        assert!(matches!(
            decode_reply(address, &frame, true),
            Err(ReplyError::ItemMismatch { received: 0xC4, .. })
        ));

        let zero_item = Address::Extended([0xA1, 0xB2, 0]);
        let mut frame = [0x6E, 0x88, 0x02, 0, 0xA1, 0, 0, 0, 0, 0, 0x15];
        let reply = decode_reply(zero_item, &frame, true).unwrap();
        assert_eq!(reply.item_echoed, Some(true));
        assert_eq!(reply.quality(), ReplyQuality::Supported);

        frame[3] = 1;
        frame[10] ^= 0x01;
        let reply = decode_reply(zero_item, &frame, true).unwrap();
        assert_eq!(reply.quality(), ReplyQuality::Unsupported);
    }
}
