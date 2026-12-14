mod common;

use hipp::ddcci::{address::Address, frames::decode_reply};
use hipp::profiles::catalog::Catalog;
use hipp::reads::{
    capture::{Capture, DecodedReading},
    policy::ReadPolicy,
    result::{Entry, Observation, Prerequisite},
};
use serde::de::DeserializeOwned;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn captures_match_decoded_baselines() {
    let mut cases = BTreeSet::new();
    find_cases(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures"),
        &mut cases,
    );
    assert!(!cases.is_empty(), "no capture fixtures");
    let catalog = common::catalog();
    for (directory, name) in cases {
        let raw = directory.join(format!("{name}.raw.json"));
        let expected = directory.join(format!("{name}.expected.json"));
        assert_capture(
            &catalog,
            read_json(&raw),
            read_json(&expected),
            &raw.display().to_string(),
        );
    }
}

fn find_cases(directory: &Path, cases: &mut BTreeSet<(PathBuf, String)>) {
    for entry in fs::read_dir(directory).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            find_cases(&entry.path(), cases);
        } else if let Some(name) = entry.file_name().to_str().and_then(|name| {
            name.strip_suffix(".raw.json")
                .or_else(|| name.strip_suffix(".expected.json"))
        }) {
            cases.insert((directory.to_owned(), name.to_owned()));
        }
    }
}

fn read_json<T: DeserializeOwned>(path: &Path) -> T {
    let file = fs::File::open(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    serde_json::from_reader(std::io::BufReader::new(file))
        .unwrap_or_else(|error| panic!("{}: {error}", path.display()))
}

fn assert_capture(
    catalog: &Catalog,
    capture: Capture,
    expected: BTreeMap<Address, DecodedReading>,
    case: &str,
) {
    assert!(capture.complete, "{case}: fixture scan did not complete");
    assert!(!expected.is_empty(), "{case}: fixture has no ground truth");
    let model_name = capture.model_name.as_deref();
    let capabilities = capture.capabilities.as_deref().map(|text| {
        let mut initial_monitor = capture.monitor.clone();
        initial_monitor.firmware = "unknown".into();
        catalog
            .parse_capabilities(&initial_monitor, model_name, text)
            .unwrap_or_else(|error| panic!("{case}: {error}"))
    });
    let policy = ReadPolicy::resolve_with_capabilities(
        catalog,
        &capture.monitor,
        model_name,
        capabilities.as_ref(),
    )
    .unwrap_or_else(|error| panic!("{case}: {error}"));

    for (address, expected) in expected {
        let reading = capture
            .readings
            .get(&address)
            .unwrap_or_else(|| panic!("{case}: {address}: missing reading"));
        let decision = policy
            .decide(address, capture.probe)
            .unwrap_or_else(|error| panic!("{case}: {address}: {error}"));
        let register = decision.register();
        let mut entry = Entry::pending(policy.profile.register(address));
        let allow_zero_item = register.is_some_and(|definition| definition.allow_zero_item);
        entry.observations = reading
            .replies
            .iter()
            .map(|raw| observation(case, address, raw, allow_zero_item))
            .collect();
        entry.decode_context = reading.context.as_ref().map(|sample| Prerequisite {
            address: sample.address,
            observation: observation(case, sample.address, &sample.reply, false),
        });
        entry.evaluate(register);
        assert_eq!(
            DecodedReading::from(&entry),
            expected,
            "{case}: VCP {address}"
        );
    }
}

fn observation(case: &str, address: Address, raw: &str, allow_zero_item: bool) -> Observation {
    let bytes: Vec<_> = raw
        .split_whitespace()
        .map(|byte| {
            u8::from_str_radix(byte, 16)
                .unwrap_or_else(|error| panic!("{case}: {address}: {error}; frame: {raw}"))
        })
        .collect();
    Observation {
        reply: decode_reply(address, &bytes, allow_zero_item)
            .unwrap_or_else(|error| panic!("{case}: {address}: {error}; frame: {raw}")),
        raw_frame: raw.into(),
    }
}
