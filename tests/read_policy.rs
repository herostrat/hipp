use hipp::ddcci::address::Address;
use hipp::profiles::{catalog::Catalog, profile::MonitorModel};
use hipp::reads::policy::{ReadOptions, ReadPolicy};

const STANDARD: &str = r#"{
    "schema_version": 1,
    "scope": {"level": "standard", "id": "standard"},
    "registers": [
        {"address": "AA", "name": "Readable", "access": {"mode": "read_only", "data_kind": "scalar", "write_risk": "not_applicable"}},
        {"address": "AB", "name": "Unverified"},
        {"address": "AC", "name": "Action", "access": {"mode": "action", "data_kind": "scalar", "write_risk": "destructive"}},
        {"address": "AD", "name": "Table", "access": {"mode": "read_only", "data_kind": "table", "write_risk": "not_applicable"}},
        {"address": "AE", "name": "Selector", "access": {"mode": "selector", "data_kind": "selector", "write_risk": "unknown"}},
        {"address": "AF", "name": "Explicit block", "access": {"mode": "read_only", "data_kind": "scalar", "write_risk": "not_applicable", "direct_read_blocked": true}}
    ]
}"#;

fn monitor(firmware: &str) -> MonitorModel {
    MonitorModel {
        manufacturer: "TST".into(),
        product_code: 1,
        firmware: firmware.into(),
    }
}

#[test]
fn probing_relaxes_verification_but_never_bypasses_read_blocks() {
    let catalog = Catalog::parse([STANDARD]).unwrap();
    let policy = ReadPolicy::resolve(&catalog, &monitor("unknown"), None).unwrap();
    let plan = policy.scan(ReadOptions::default());
    assert!(plan[&Address::Vcp(0xAA)].is_ok());
    assert!(plan[&Address::Vcp(0xAB)].is_err());

    let probe = policy.scan(ReadOptions {
        probe: true,
        ..Default::default()
    });
    assert!(probe[&Address::Vcp(0xAB)].is_ok());
    for code in 0xAC..=0xAF {
        let address = Address::Vcp(code);
        assert!(probe[&address].is_err(), "{address}");
        assert!(policy.decide(address, true).is_err(), "{address}");
    }
}

#[test]
fn extended_reads_require_both_a_definition_and_advertisement() {
    let vendor = r#"{
        "schema_version": 1,
        "scope": {"level": "vendor", "id": "vendor", "match": [{"mfg": "TST"}]},
        "registers": [
            {"address": "AABC01", "name": "Advertised", "access": {"mode": "read_only", "data_kind": "scalar", "write_risk": "not_applicable"}},
            {"address": "AABC02", "name": "Unadvertised", "access": {"mode": "read_only", "data_kind": "scalar", "write_risk": "not_applicable"}}
        ]
    }"#;
    let catalog = Catalog::parse([STANDARD, vendor]).unwrap();
    let monitor = monitor("unknown");
    let caps = catalog
        .parse_capabilities(&monitor, None, "(vcp(AABC01 AABC03))")
        .unwrap();
    let policy =
        ReadPolicy::resolve_with_capabilities(&catalog, &monitor, None, Some(&caps)).unwrap();
    let advertised = "AABC01".parse().unwrap();
    let plan = policy.scan(ReadOptions {
        probe: true,
        ..Default::default()
    });
    assert!(plan[&advertised].is_ok());
    assert!(policy.scan(ReadOptions::default())[&advertised].is_ok());
    for code in ["AABC02", "AABC03"] {
        let address = code.parse().unwrap();
        assert!(plan[&address].is_err(), "{address}");
        assert!(policy.decide(address, true).is_err(), "{address}");
    }
}

#[test]
fn unknown_firmware_cannot_bypass_a_revision_specific_read_block() {
    let firmware = r#"{
        "schema_version": 1,
        "scope": {"level": "firmware", "id": "firmware", "match": [{"mfg": "TST", "product_code": 1, "firmware": "1.5"}]},
        "overrides": [
            {"address": "AA", "access": {"mode": "echo", "data_kind": "scalar", "write_risk": "not_applicable"}}
        ]
    }"#;
    let catalog = Catalog::parse([STANDARD, firmware]).unwrap();
    let address = Address::Vcp(0xAA);
    for version in ["unknown", "1.5"] {
        let policy = ReadPolicy::resolve(&catalog, &monitor(version), None).unwrap();
        assert!(policy.decide(address, true).is_err(), "{version}");
    }
    let other = ReadPolicy::resolve(&catalog, &monitor("1.6"), None).unwrap();
    assert!(other.decide(address, false).is_ok());
}

#[test]
fn scan_reads_catalog_definitions_and_raw_advertised_addresses_but_keeps_blocks() {
    let catalog = Catalog::parse([STANDARD]).unwrap();
    let monitor = monitor("unknown");
    let caps = catalog
        .parse_capabilities(&monitor, None, "(vcp(AA AB AF F0))")
        .unwrap();
    let policy =
        ReadPolicy::resolve_with_capabilities(&catalog, &monitor, None, Some(&caps)).unwrap();
    let plan = policy.scan(ReadOptions::default());
    assert!(plan[&Address::Vcp(0xAA)].is_ok());
    assert!(plan[&Address::Vcp(0xAB)].is_ok());
    assert!(
        plan[&Address::Vcp(0xAB)]
            .as_ref()
            .unwrap()
            .register()
            .is_some()
    );
    assert!(plan[&Address::Vcp(0xF0)].is_ok());
    assert!(
        plan[&Address::Vcp(0xF0)]
            .as_ref()
            .unwrap()
            .register()
            .is_none()
    );
    assert!(plan[&Address::Vcp(0xAF)].is_err());
    for code in [0xAB, 0xF0] {
        assert!(policy.decide(Address::Vcp(code), false).is_err());
        assert!(policy.decide(Address::Vcp(code), true).is_ok());
    }
    assert!(policy.decide(Address::Vcp(0xAF), true).is_err());
}

#[test]
fn a_read_prerequisite_requires_a_readable_register_and_a_successful_matching_value() {
    let vendor = r#"{
        "schema_version": 1,
        "scope": {"level": "vendor", "id": "vendor", "match": [{"mfg": "TST"}]},
        "registers": [
            {"address": "BA", "name": "Guarded", "access": {"mode": "read_only", "data_kind": "scalar", "write_risk": "not_applicable", "read_when": {"register": "AA", "values": [7]}}},
            {"address": "BB", "name": "Blocked guard", "access": {"mode": "read_only", "data_kind": "scalar", "write_risk": "not_applicable", "read_when": {"register": "AC", "values": [7]}}},
            {"address": "BC", "name": "Nested guard", "access": {"mode": "read_only", "data_kind": "scalar", "write_risk": "not_applicable", "read_when": {"register": "BA", "values": [7]}}}
        ]
    }"#;
    let catalog = Catalog::parse([STANDARD, vendor]).unwrap();
    let policy = ReadPolicy::resolve(&catalog, &monitor("unknown"), None).unwrap();
    let decision = policy.decide(Address::Vcp(0xBA), false).unwrap();
    let guard = decision.prerequisite.unwrap();
    assert!(guard.allows(0, 7));
    assert!(!guard.allows(0, 8));
    assert!(!guard.allows(1, 7));
    assert!(policy.decide(Address::Vcp(0xBB), true).is_err());
    assert!(policy.decide(Address::Vcp(0xBC), true).is_err());
}
