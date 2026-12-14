use super::{load_catalog, output::print_json};
use hipp::ddcci::address::Address;
use hipp::profiles::profile::MonitorModel;
use std::fs;
use std::path::Path;

pub(super) fn info(
    address: Address,
    catalog_path: Option<&Path>,
    monitor: Option<&MonitorModel>,
    model_name: Option<&str>,
    capabilities_file: Option<&Path>,
) -> Result<(), String> {
    let generic = MonitorModel {
        manufacturer: "UNK".into(),
        product_code: 0,
        firmware: "unknown".into(),
    };
    let catalog = load_catalog(catalog_path)?;
    let monitor = monitor.unwrap_or(&generic);
    let capabilities = capabilities_file
        .map(|path| {
            load(path, |text| {
                catalog.parse_capabilities(monitor, model_name, text)
            })
        })
        .transpose()?;
    let profile = catalog.resolve_with_capabilities(monitor, model_name, capabilities.as_ref())?;
    let register = profile
        .register(address)
        .ok_or_else(|| format!("{address}: no register definition"))?;
    if capabilities.is_none() && profile.model_metadata.is_none() {
        return print_json(register);
    }
    let mut output = serde_json::json!({"register": register});
    if let Some(model) = &profile.model_metadata {
        output["model"] = serde_json::to_value(model).map_err(|error| error.to_string())?;
    }
    if let Some(capabilities) = capabilities {
        let subcodes = match address {
            Address::Vcp(code) => capabilities.subcodes(code).map(|subcodes| {
                subcodes
                    .iter()
                    .map(|(code, values)| (format!("{code:02X}"), values))
                    .collect::<std::collections::BTreeMap<_, _>>()
            }),
            Address::Extended(_) => None,
        };
        output["capabilities"] = serde_json::json!({
            "advertised": capabilities.is_advertised(address),
            "values": capabilities.values(address),
            "subcodes": subcodes
        });
    }
    print_json(&output)
}

fn load<T>(path: &Path, parse: impl FnOnce(&str) -> Result<T, String>) -> Result<T, String> {
    let result = fs::read_to_string(path)
        .map_err(|error| error.to_string())
        .and_then(|contents| parse(&contents));
    result.map_err(|error| format!("{}: {error}", path.display()))
}
