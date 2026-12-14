mod args;
mod info;
#[cfg(target_os = "linux")]
mod live;
mod output;

use args::{Args, Command};
use clap::Parser;
use hipp::profiles::catalog::Catalog;
#[cfg(target_os = "linux")]
use hipp::reads::policy::ReadOptions;
#[cfg(target_os = "linux")]
use hipp::transport::linux::{discovery, session};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

const INSTALLED_CATALOG: &str = "/usr/share/hipp/profiles/layers";

fn load_catalog(path: Option<&Path>) -> Result<Catalog, String> {
    if let Some(path) = path {
        return Catalog::load(path);
    }
    if let Some(path) = checkout_catalog() {
        return Catalog::load(&path);
    }
    let installed = Path::new(INSTALLED_CATALOG);
    if installed.exists() {
        return Catalog::load(installed)
            .map_err(|error| format!("{error}; use --catalog DIR to select a catalog"));
    }
    // Fall back to the catalog embedded at build time (for example after `cargo install`).
    Catalog::bundled()
}

fn checkout_catalog() -> Option<PathBuf> {
    // Anchor the development catalog to the executable, not to the caller's directory.
    let executable = std::env::current_exe().ok()?.canonicalize().ok()?;
    let build = executable.parent()?;
    let target = build.parent()?;
    let checkout = target.parent()?;
    if matches!(build.file_name()?.to_str()?, "debug" | "release")
        && target.file_name()? == "target"
        && checkout.join("Cargo.toml").is_file()
    {
        return Some(checkout.join("profiles/layers"));
    }
    None
}

pub fn run() -> ExitCode {
    match dispatch(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("hipp: {}", output::plain_text(&error));
            ExitCode::FAILURE
        }
    }
}

fn dispatch(args: Args) -> Result<(), String> {
    match args.command {
        #[cfg(target_os = "linux")]
        Command::Detect => output::print_json(&discovery::discover()?),
        #[cfg(target_os = "linux")]
        Command::Capabilities(target) => {
            session::handle_interrupts()?;
            println!(
                "{}",
                target
                    .open()?
                    .read_capabilities()
                    .map_err(|error| error.to_string())?
            );
            Ok(())
        }
        Command::Info {
            address,
            definitions,
            monitor,
            model_name,
            capabilities_file,
        } => info::info(
            address,
            definitions.catalog.as_deref(),
            monitor.as_ref(),
            model_name.as_deref(),
            capabilities_file.as_deref(),
        ),
        #[cfg(target_os = "linux")]
        Command::Scan {
            definitions,
            target,
            probe,
            vendor,
            dry_run,
            raw,
            capture,
        } => live::live(
            definitions.catalog.as_deref(),
            target,
            ReadOptions { probe, vendor },
            None,
            dry_run,
            raw,
            capture.as_deref(),
        ),
        #[cfg(target_os = "linux")]
        Command::Get {
            address,
            definitions,
            target,
            probe,
            raw,
        } => live::live(
            definitions.catalog.as_deref(),
            target,
            ReadOptions {
                probe,
                ..ReadOptions::default()
            },
            Some(address),
            false,
            raw,
            None,
        ),
    }
}
