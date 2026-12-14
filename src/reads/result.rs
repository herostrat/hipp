use crate::ddcci::address::Address;
use crate::ddcci::frames::{Reply, ReplyQuality};
use crate::profiles::register::Register;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Ord, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Read,
    Unknown,
    Unsupported,
    Uncorrelated,
    Inconsistent,
    Skipped,
    Error,
    NotReached,
}

impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Read => "decoded",
            Self::Unknown => "raw",
            Self::Unsupported => "unsup.",
            Self::Uncorrelated => "no ID",
            Self::Inconsistent => "differs",
            Self::Skipped => "skipped",
            Self::Error => "error",
            Self::NotReached => "unread",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Observation {
    pub reply: Reply,
    pub raw_frame: String,
}

#[derive(Debug)]
pub struct Prerequisite {
    pub address: Address,
    pub observation: Observation,
}

#[derive(Debug)]
pub struct Entry {
    pub name: Option<String>,
    pub status: Status,
    pub value: Option<String>,
    pub candidate_value: Option<String>,
    pub reason: Option<String>,
    pub prerequisite: Option<Prerequisite>,
    pub decode_context: Option<Prerequisite>,
    pub observations: Vec<Observation>,
}

impl Entry {
    pub fn pending(register: Option<&Register>) -> Self {
        Self {
            name: register.map(|register| register.name.clone()),
            status: Status::NotReached,
            value: None,
            candidate_value: None,
            reason: None,
            prerequisite: None,
            decode_context: None,
            observations: Vec::new(),
        }
    }

    pub fn evaluate(&mut self, register: Option<&Register>) {
        self.value = None;
        self.candidate_value = None;
        let Some(first) = self.observations.first() else {
            return;
        };
        let reply = &first.reply;
        let context = self.decode_context.as_ref().and_then(|sample| {
            let reply = &sample.observation.reply;
            (reply.result_code == 0 && reply.item_echoed != Some(false))
                .then_some((sample.address, reply.bytes))
        });
        self.status = if self
            .observations
            .iter()
            .any(|sample| sample.reply != *reply)
        {
            Status::Inconsistent
        } else if self
            .observations
            .iter()
            .any(|sample| sample.reply.quality() == ReplyQuality::Uncorrelated)
        {
            if reply.result_code == 0 && self.observations.len() > 1 {
                self.candidate_value = register.and_then(|register| {
                    register.interpret_reply_with_context(reply.bytes, context)
                });
            }
            Status::Uncorrelated
        } else if reply.quality() == ReplyQuality::Unsupported {
            Status::Unsupported
        } else if let Some(register) = register {
            self.value = register.interpret_reply_with_context(reply.bytes, context);
            if self.value.is_some() {
                Status::Read
            } else {
                Status::Unknown
            }
        } else {
            Status::Unknown
        };
    }
}
