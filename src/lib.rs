//! Read-only DDC/CI register access and a layered JSON monitor catalog.
//!
//! The crate parses DDC/CI frames and capabilities strings, resolves layered
//! vendor/model profiles, plans read-only register reads, and decodes replies
//! according to catalog value formats.

pub mod ddcci;
pub mod profiles;
pub mod reads;
pub mod transport;
