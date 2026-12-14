use hipp::profiles::catalog::Catalog;
use std::path::Path;

pub fn catalog() -> Catalog {
    Catalog::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("profiles/layers")).unwrap()
}
