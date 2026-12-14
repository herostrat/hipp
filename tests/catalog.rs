use hipp::profiles::{catalog::Catalog, profile::MonitorModel};
use serde_json::json;

const STANDARD: &str = r#"{
    "schema_version": 1,
    "scope": {"level": "standard", "id": "standard"},
    "registers": [{"address": "AA", "name": "Sample", "note": "default"}]
}"#;

fn monitor(manufacturer: &str, product_code: u16, firmware: &str) -> MonitorModel {
    MonitorModel {
        manufacturer: manufacturer.into(),
        product_code,
        firmware: firmware.into(),
    }
}

#[test]
fn layer_specificity_determines_overrides_regardless_of_load_order() {
    let layer = |level, selector, note| {
        json!({
            "schema_version": 1,
            "scope": {"level": level, "id": level, "match": [selector]},
            "overrides": [{"address": "AA", "note": note}]
        })
        .to_string()
    };
    let vendor = layer("vendor", json!({"mfg": "TST"}), "vendor");
    let model = layer("model", json!({"mfg": "TST", "product_code": 1}), "model");
    let firmware = layer(
        "firmware",
        json!({"mfg": "TST", "product_code": 1, "firmware": "1.5"}),
        "firmware",
    );
    let layers = [STANDARD, &vendor, &model, &firmware];

    for catalog in [
        Catalog::parse(layers).unwrap(),
        Catalog::parse(layers.into_iter().rev()).unwrap(),
    ] {
        for (identity, expected) in [
            (monitor("TST", 1, "1.5"), "firmware"),
            (monitor("TST", 1, "1.6"), "model"),
            (monitor("TST", 2, "1.5"), "vendor"),
            (monitor("OTH", 1, "1.5"), "default"),
        ] {
            let profile = catalog.resolve(&identity).unwrap();
            let register = profile.register("AA".parse().unwrap()).unwrap();
            assert_eq!(register.note.as_deref(), Some(expected), "{identity:?}");
            assert_eq!(register.name, "Sample");
        }
    }
}

#[test]
fn ambiguous_siblings_are_reported_instead_of_picking_one() {
    let family = r#"{
        "schema_version": 1,
        "scope": {"level": "family", "id": "family", "match": [{"mfg": "TST", "advertised_all": ["AB"]}]}
    }"#;
    let by_name = r#"{
        "schema_version": 1,
        "scope": {"level": "family", "id": "by-name", "extends": "family",
                  "match": [{"model_name_pattern": "^Panel$"}]}
    }"#;
    let by_product = r#"{
        "schema_version": 1,
        "scope": {"level": "family", "id": "by-product", "extends": "family",
                  "match": [{"product_code": 2}]}
    }"#;
    let catalog = Catalog::parse([by_product, family, STANDARD, by_name]).unwrap();
    let identity = monitor("TST", 2, "unknown");
    let model = Some("Panel");
    assert!(catalog.needs_capabilities(&identity, model));
    assert_eq!(
        catalog
            .resolve_with_model_name(&identity, model)
            .unwrap()
            .layer_ids,
        ["standard"]
    );

    let caps = catalog
        .parse_capabilities(&identity, model, "(vcp(AB))")
        .unwrap();
    let error = catalog
        .resolve_with_capabilities(&identity, model, Some(&caps))
        .unwrap_err();
    assert!(
        error.contains("ambiguous") && error.contains("by-name") && error.contains("by-product")
    );
}

#[test]
fn duplicate_layer_ids_are_rejected() {
    assert!(
        Catalog::parse([STANDARD, STANDARD])
            .unwrap_err()
            .contains("duplicate layer ID")
    );
}

#[test]
fn an_override_must_refer_to_an_existing_definition() {
    let vendor = r#"{
        "schema_version": 1,
        "scope": {"level": "vendor", "id": "vendor", "match": [{"mfg": "TST"}]},
        "overrides": [{"address": "AB", "note": "missing definition"}]
    }"#;
    let catalog = Catalog::parse([STANDARD, vendor]).unwrap();
    let error = catalog.resolve(&monitor("TST", 1, "unknown")).unwrap_err();
    assert!(error.contains("undefined address AB"), "{error}");
}

#[test]
fn invalid_access_metadata_is_rejected() {
    for (metadata, expected) in [
        (
            r#""read_when": {"register": "AABC01", "values": [1]}"#,
            "invalid read prerequisite",
        ),
        (
            r#""selectors": {"0G": {"name": "Bad", "format": {"kind": "raw"}}}"#,
            "invalid selector",
        ),
        (
            r#""selectors": {"18": {"name": "Bad", "format": {"kind": "enum", "labels": []}}}"#,
            "invalid selector",
        ),
    ] {
        let layer = format!(
            r#"{{
                "schema_version": 1,
                "scope": {{"level": "vendor", "id": "vendor", "match": [{{"mfg": "TST"}}]}},
                "overrides": [{{"address": "AA", "access": {{"mode": "read_only", "data_kind": "scalar", "write_risk": "not_applicable", {metadata}}}}}]
            }}"#
        );
        let error = Catalog::parse([STANDARD, layer.as_str()]).unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn invalid_catalog_schema_is_rejected() {
    for (document, expected) in [
        (
            STANDARD.replace("\"schema_version\": 1", "\"schema_version\": 2"),
            "unsupported catalog layer version",
        ),
        (
            STANDARD.replace("\"level\"", "\"kind\""),
            "unknown field `kind`",
        ),
        (
            STANDARD.replace("\"id\": \"standard\"", "\"sources\": []"),
            "unknown field `sources`",
        ),
    ] {
        let error = Catalog::parse([document.as_str()]).unwrap_err();
        assert!(error.contains(expected), "{error}");
    }
}
