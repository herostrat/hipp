use crate::ddcci::address::Address;
use crate::profiles::profile::MonitorModel;
use crate::reads::result::{Entry, Prerequisite, Status};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Deserialize, Serialize)]
pub struct Capture {
    pub monitor: MonitorModel,
    pub model_name: Option<String>,
    pub capabilities: Option<String>,
    pub complete: bool,
    #[serde(default)]
    pub probe: bool,
    pub readings: BTreeMap<Address, CapturedReading>,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct DecodedReading {
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub candidate: Option<String>,
}

impl From<&Entry> for DecodedReading {
    fn from(entry: &Entry) -> Self {
        Self {
            status: entry.status,
            name: entry.name.clone(),
            value: entry.value.clone(),
            candidate: entry.candidate_value.clone(),
        }
    }
}

#[derive(Deserialize, Serialize)]
pub struct CapturedReading {
    pub replies: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prerequisite: Option<CapturedSample>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub context: Option<CapturedSample>,
}

#[derive(Deserialize, Serialize)]
pub struct CapturedSample {
    pub address: Address,
    pub reply: String,
}

impl Capture {
    pub fn record(&mut self, address: Address, entry: &Entry) {
        if entry.observations.is_empty()
            && entry.prerequisite.is_none()
            && entry.decode_context.is_none()
        {
            return;
        }
        self.readings.insert(
            address,
            CapturedReading {
                replies: entry
                    .observations
                    .iter()
                    .map(|sample| sample.raw_frame.clone())
                    .collect(),
                prerequisite: entry.prerequisite.as_ref().map(CapturedSample::from),
                context: entry.decode_context.as_ref().map(CapturedSample::from),
            },
        );
    }

    pub fn save(
        &self,
        path: &Path,
        decoded: &BTreeMap<Address, DecodedReading>,
    ) -> io::Result<(PathBuf, PathBuf)> {
        if !path.is_dir() {
            return Err(if path.exists() {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    format!("capture path {} is not a directory", path.display()),
                )
            } else {
                io::Error::new(
                    io::ErrorKind::NotFound,
                    format!("capture directory {} does not exist", path.display()),
                )
            });
        }
        self.save_numbered(path, decoded)
    }

    fn save_numbered(
        &self,
        directory: &Path,
        decoded: &BTreeMap<Address, DecodedReading>,
    ) -> io::Result<(PathBuf, PathBuf)> {
        let manufacturer = self.monitor.manufacturer.to_ascii_lowercase();
        let mut model = filename_part(self.model_name.as_deref().unwrap_or_default());
        if model.is_empty() {
            model = format!("{:04x}", self.monitor.product_code);
        }
        let firmware = filename_part(&self.monitor.firmware);
        let prefix = format!("{manufacturer}-{model}-fw-{firmware}-");

        let mut last = 0_u32;
        for entry in fs::read_dir(directory)? {
            let filename = entry?.file_name();
            if let Some(number) = filename.to_str().and_then(|name| {
                let suffix = name.strip_prefix(&prefix)?;
                let number = suffix
                    .strip_suffix(".raw.json")
                    .or_else(|| suffix.strip_suffix(".expected.json"))?;
                number.parse::<u32>().ok()
            }) {
                last = last.max(number);
            }
        }
        loop {
            last = last.checked_add(1).ok_or_else(|| {
                io::Error::other(format!("capture numbers exhausted for {prefix}"))
            })?;
            let path = directory.join(format!("{prefix}{last:03}.raw.json"));
            match self.save_pair(&path, decoded) {
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                result => return result,
            }
        }
    }

    fn save_pair(
        &self,
        path: &Path,
        decoded: &BTreeMap<Address, DecodedReading>,
    ) -> io::Result<(PathBuf, PathBuf)> {
        let expected = if path.extension().is_some_and(|ext| ext == "json")
            && path
                .file_stem()
                .is_some_and(|stem| Path::new(stem).extension().is_some_and(|ext| ext == "raw"))
        {
            path.with_extension("").with_extension("expected.json")
        } else {
            path.with_extension("expected.json")
        };
        write_new(path, self)?;
        if let Err(error) = write_new(&expected, decoded) {
            let _ = fs::remove_file(path);
            return Err(error);
        }
        Ok((path.to_owned(), expected))
    }
}

fn filename_part(text: &str) -> String {
    text.split(|character: char| !character.is_ascii_alphanumeric() && character != '.')
        .map(|part| part.trim_matches('.'))
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_ascii_lowercase()
}

fn write_new(path: &Path, data: &impl Serialize) -> io::Result<()> {
    let error = |error: io::Error| {
        io::Error::new(
            error.kind(),
            format!("cannot write capture {}: {error}", path.display()),
        )
    };
    let mut file = File::create_new(path).map_err(error)?;
    let result = serde_json::to_writer_pretty(&mut file, data)
        .map_err(io::Error::from)
        .and_then(|()| file.write_all(b"\n"));
    if let Err(failure) = result {
        drop(file);
        let _ = fs::remove_file(path);
        return Err(error(failure));
    }
    Ok(())
}

impl From<&Prerequisite> for CapturedSample {
    fn from(sample: &Prerequisite) -> Self {
        Self {
            address: sample.address,
            reply: sample.observation.raw_frame.clone(),
        }
    }
}
