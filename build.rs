use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = PathBuf::from(
        env::var_os("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR is set by Cargo"),
    );
    let layers_dir = manifest_dir.join("profiles/layers");
    println!("cargo:rerun-if-changed=profiles/layers");
    let mut layers = Vec::new();
    collect(&manifest_dir, &layers_dir, true, &mut layers);
    layers.sort_unstable();

    let mut generated = String::from("pub static LAYERS: &[(&str, &str)] = &[\n");
    for relative in &layers {
        let include_path = format!("/profiles/layers/{relative}");
        generated.push_str(&format!(
            "    ({relative:?}, include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), {include_path:?}))),\n"
        ));
    }
    generated.push_str("];\n");

    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo"));
    fs::write(out_dir.join("bundled_layers.rs"), generated).expect("write the bundled layer list");
}

fn collect(manifest_dir: &Path, directory: &Path, allow_subdirs: bool, layers: &mut Vec<String>) {
    rerun_if_changed(manifest_dir, directory);
    let mut entries: Vec<_> = fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("{}: {error}", directory.display()))
        .collect::<Result<_, _>>()
        .unwrap_or_else(|error| panic!("{}: {error}", directory.display()));
    entries.sort_unstable_by_key(|entry| entry.file_name());
    for entry in entries {
        let path = entry.path();
        let file_type = entry
            .file_type()
            .unwrap_or_else(|error| panic!("{}: {error}", path.display()));
        if file_type.is_symlink() {
            panic!(
                "{}: symbolic links are not allowed in a catalog",
                path.display()
            );
        }
        if path.extension().is_some_and(|ext| ext == "json") {
            if !file_type.is_file() {
                panic!("{}: layer must be a regular file", path.display());
            }
            rerun_if_changed(manifest_dir, &path);
            let relative = path
                .strip_prefix(manifest_dir.join("profiles/layers"))
                .expect("layer is below the catalog directory");
            layers.push(relative_path(relative));
        } else if allow_subdirs && file_type.is_dir() {
            collect(manifest_dir, &path, false, layers);
        }
    }
}

fn rerun_if_changed(manifest_dir: &Path, path: &Path) {
    let relative = path
        .strip_prefix(manifest_dir)
        .expect("path is below the manifest directory");
    println!("cargo:rerun-if-changed={}", relative.display());
}

fn relative_path(path: &Path) -> String {
    path.components()
        .map(|component| {
            component
                .as_os_str()
                .to_str()
                .expect("layer path is not UTF-8")
        })
        .collect::<Vec<_>>()
        .join("/")
}
