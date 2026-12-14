use clap::{Parser, Subcommand};
use hipp::ddcci::address::Address;
use hipp::profiles::profile::MonitorModel;
#[cfg(target_os = "linux")]
use hipp::transport::linux::{i2c::I2cMethod, session::Session};
use std::path::PathBuf;

#[derive(Parser)]
#[command(version, about = "Show monitor settings and inspect DDC/CI reads")]
pub(super) struct Args {
    #[command(subcommand)]
    pub(super) command: Command,
}

#[derive(clap::Args)]
pub(super) struct CatalogArgs {
    /// Load the complete JSON catalog from this directory instead of the default location.
    #[arg(long)]
    pub(super) catalog: Option<PathBuf>,
}

#[derive(Subcommand)]
pub(super) enum Command {
    /// List connected DRM displays and their I²C candidates, without opening /dev/i2c-*.
    #[cfg(target_os = "linux")]
    Detect,
    /// Scan advertised VCP registers; opt in to additional probes.
    #[cfg(target_os = "linux")]
    Scan {
        #[command(flatten)]
        definitions: CatalogArgs,
        #[command(flatten)]
        target: LiveTarget,
        /// Probe unadvertised one-byte addresses.
        #[arg(long)]
        probe: bool,
        /// Restrict one-byte addresses to E0–FF.
        #[arg(long)]
        vendor: bool,
        /// Preview the plan from sysfs without opening the bus.
        #[arg(long)]
        dry_run: bool,
        /// Save numbered raw and decoded JSON files in the current directory.
        #[arg(long, value_name = "PATH", num_args = 0..=1, default_missing_value = ".", conflicts_with = "dry_run")]
        capture: Option<PathBuf>,
        /// Include skipped probes, raw frames and diagnostics.
        #[arg(long)]
        raw: bool,
    },
    /// Read one direct (non-table) VCP register.
    #[cfg(target_os = "linux")]
    Get {
        address: Address,
        #[command(flatten)]
        definitions: CatalogArgs,
        #[command(flatten)]
        target: LiveTarget,
        /// Allow a raw Get VCP probe when direct reading is unverified.
        #[arg(long)]
        probe: bool,
        /// Include raw frames and diagnostics.
        #[arg(long)]
        raw: bool,
    },
    /// Read the actual capabilities string over Linux I²C.
    #[cfg(target_os = "linux")]
    Capabilities(LiveTarget),
    /// Show a register definition without accessing the monitor.
    Info {
        address: Address,
        #[command(flatten)]
        definitions: CatalogArgs,
        /// Identity as MFG:HEX-PRODUCT:FW (defaults to generic MCCS).
        #[arg(long, value_parser = parse_monitor)]
        monitor: Option<MonitorModel>,
        #[arg(long, requires = "monitor")]
        model_name: Option<String>,
        /// Apply catalog rules using a saved DDC/CI capabilities string.
        #[arg(long, requires = "monitor", value_name = "FILE")]
        capabilities_file: Option<PathBuf>,
    },
}

#[cfg(target_os = "linux")]
#[derive(clap::Args)]
pub(super) struct LiveTarget {
    /// DRM connector name from `detect`, e.g. card1-DP-3.
    #[arg(long)]
    pub(super) connector: String,
    /// Select another I²C adapter associated with this connector.
    #[arg(long)]
    pub(super) bus: Option<u32>,
    /// Open the DDC/CI bus without valid DRM EDID identity.
    /// This uses generic MCCS definitions and does not confirm the target model.
    #[arg(long)]
    pub(super) allow_missing_edid: bool,
    /// Use read/write syscalls or separate single-message I2C_RDWR ioctls.
    #[arg(long, value_enum, default_value = "file")]
    i2c_method: MethodArg,
    /// Delay in milliseconds between the request and its reply.
    #[arg(long, default_value_t = 80, value_parser = clap::value_parser!(u64).range(40..=500))]
    delay_ms: u64,
}

#[cfg(target_os = "linux")]
#[derive(Clone, Copy, clap::ValueEnum)]
enum MethodArg {
    File,
    Rdwr,
}

#[cfg(target_os = "linux")]
impl LiveTarget {
    pub(super) fn open(&self) -> Result<Session, String> {
        let method = match self.i2c_method {
            MethodArg::File => I2cMethod::File,
            MethodArg::Rdwr => I2cMethod::Rdwr,
        };
        Session::open(
            &self.connector,
            self.bus,
            method,
            self.delay_ms,
            self.allow_missing_edid,
        )
    }
}

fn parse_monitor(identity: &str) -> Result<MonitorModel, String> {
    let mut fields = identity.split(':');
    let (Some(mfg), Some(product), Some(firmware), None) =
        (fields.next(), fields.next(), fields.next(), fields.next())
    else {
        return Err("expected MFG:HEX-PRODUCT:FW".into());
    };
    if product.len() != 4 || !product.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("product code must be four hexadecimal digits".into());
    }
    Ok(MonitorModel {
        manufacturer: mfg.into(),
        product_code: u16::from_str_radix(product, 16).map_err(|error| error.to_string())?,
        firmware: firmware.into(),
    })
}
