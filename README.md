# hipp

Read-only DDC/CI monitor register reader for Linux with a layered JSON
register catalog. The name comes from *I fucking hate proprietary protocols*
(or, more politely, **h**ate **i**mposed **p**roprietary **p**rotocols).

`hipp` reads monitor capabilities, standard MCCS VCP registers, and
extended vendor registers. It never sends DDC/CI writes, resets, or firmware
commands.

## Documentation

- [Manufacturer register reference](docs/README.md)
- [Manufacturer index and protocol references](docs/vendors.md)
- [Catalog schema and register template](profiles/SCHEMA.md)

## Requirements

- Linux with DRM/sysfs and `/dev/i2c-*` access to the display adapter
- Rust 1.88 or newer (edition 2024)

## Build and quick start

```sh
cargo build --locked --release
./target/release/hipp detect
./target/release/hipp info 10
./target/release/hipp get 10 --connector CONNECTOR
./target/release/hipp scan --connector CONNECTOR
```

Replace `CONNECTOR` with a connector shown by `detect`.

## Commands

| Command | Purpose |
|---|---|
| `detect` | List connected DRM displays and their associated I²C adapters without opening `/dev/i2c-*`. |
| `capabilities` | Read the capabilities string reported by the display. Requires `--connector`. |
| `get ADDRESS` | Read one direct, non-table VCP register. Use two hex digits for a standard address or six for an extended address. `--probe` allows a raw read when direct reading is unverified. |
| `scan` | Read directly readable catalog registers and advertised one-byte or extended items. Catalog read blocks apply. Use `--dry-run` to preview the plan from sysfs without opening the bus. |
| `info ADDRESS` | Show a register definition offline. Use `--monitor MFG:HEX-PRODUCT:FW` to select model-specific definitions. |

Advertised one-byte addresses are read even without a verified direct-read
definition; those without a decoder are captured as raw replies. `--raw`
shows skipped probes, raw frames, and diagnostics. In live output, `decoded*`
marks a candidate value whose register ID was not verified.

`scan --probe` tries unadvertised one-byte addresses in addition to catalog
definitions. Some monitors return stale payloads for unadvertised addresses;
`--probe` never bypasses a known read block. `--vendor` restricts one-byte
addresses to `E0`–`FF`. Catalog layers can require advertisement for their
definitions through `read_advertisement`.

`scan` reads the firmware version through `C9` when the selected catalog
allows a direct read. If capabilities needed for catalog selection are
unavailable, `scan` continues with directly readable definitions selected
from the monitor identity and reports the result as incomplete.

If the preferred I²C adapter fails, `--bus N` selects another adapter listed
for the connector by `detect`. `--i2c-method file|rdwr` selects the I²C
transfer path and `--delay-ms N` adjusts the reply delay (40–500 ms). Live
commands (`scan`, `get`, `capabilities`) accept these target options.

For research hardware with missing or malformed DRM EDID,
`--allow-missing-edid` opens the bus using generic `UNK:0000:unknown` MCCS
definitions. This is an explicit diagnostic opt-in: the target model remains
unverified, vendor-specific definitions are not assumed, and read results do
not confirm that a register is supported. It still requires an I²C adapter
associated with the selected DRM connector and performs only read operations.

## Captures and regression fixtures

```sh
hipp scan --connector CONNECTOR --capture [DIR]
```

This writes a numbered pair of JSON files in the current directory (or
`DIR`), for example `aoc-cu34e4cv-fw-1.5-001.raw.json` with the raw replies and
`aoc-cu34e4cv-fw-1.5-001.expected.json` with the decoded results. Captures
are marked incomplete when capabilities cannot be read or parsed. The counter
advances separately per manufacturer, model, and firmware.

Place a pair anywhere under `tests/fixtures/` to verify that the current
catalog and decoder still produce the same decoded results:

```sh
cargo test --locked --test capture
```

The expected file is a regression baseline. Review intentional decoder
changes before replacing it. Model- and register-specific decode expectations
belong in these fixtures rather than in hard-coded Rust tests.

## Offline inspection

```sh
hipp info E1 --monitor HPN:0000:unknown --capabilities-file caps.txt
hipp info F8E151 --monitor AOC:0000:unknown --capabilities-file caps.txt
hipp info E7 --monitor GBT:2723:unknown
hipp info E5 --monitor VSC:0000:unknown --model-name XG270
```

`info` prints the resolved register definition. For known models it also
includes matching model metadata. With `--capabilities-file`, it reports the
advertised values or subcodes separately from the register definition. These
are announcements, not current register contents. A nested VCP list on a
monitor with catalog-defined `access.selectors` identifies the packed subcode
format; in that format, flat lists for those registers also contain subcodes.
Extended live reads require a register definition and advertisement. A
register can set `allow_zero_item` to accept a zero reply tag as a missing
item echo.

Run `hipp <command> --help` for all options.

## Catalog and schema

The catalog schema covers VCP over DDC/CI. USB/HID transports and their
command formats are outside the catalog schema.

`scan`, `get`, and `info` load one complete JSON catalog at startup:

- With `--catalog DIR`, the selected directory is loaded.
- A binary in a checkout's `target/debug` or `target/release` uses that
  checkout's `profiles/layers/` directory regardless of the current working
  directory.
- Otherwise, if `/usr/share/hipp/profiles/layers` exists, it is used.
  Install the catalog with
  `sudo install -d /usr/share/hipp/profiles && sudo cp -a profiles/layers /usr/share/hipp/profiles/`
  and keep that directory writable only by the installation owner.
- If no installed catalog directory exists (for example after
  `cargo install`), the catalog embedded at build time is used as a fallback.
  `--catalog DIR` overrides all of these choices.

The catalog supplies both register decoding and read-access rules. Use a
catalog you trust: its access metadata decides which registers the program
may query.

Layer files are JSON documents described by
[`profiles/layer.schema.json`](profiles/layer.schema.json), with shared
definitions in [`profiles/profile.schema.json`](profiles/profile.schema.json).
The schemas use JSON Schema draft 2020-12.
Standard MCCS lives in `profiles/layers/standard/mccs.json`; vendor, family,
model, and firmware layers live in the manufacturer directories below
`profiles/layers/`. A new file is picked up on the next invocation without
rebuilding. Invalid files or symlinks cause loading to fail. If two layers
match at the same level, resolution stops and reports their IDs.

See [`profiles/SCHEMA.md`](profiles/SCHEMA.md) for layer resolution, a minimal
vendor/model template, and a reference of register, format, and access fields.

## Source layout

- `src/cli/`: command arguments, offline lookup, live command flow, and output
- `src/ddcci/`: DDC/CI address syntax, wire frames, and capabilities parsing
- `src/profiles/`: catalog loading and selection, register definitions, and value decoding
- `src/reads/`: read planning and result evaluation
- `src/transport/linux/`: connector discovery, DDC/CI sessions, and I²C access

## Development

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
```

## License

MIT. See [`LICENSE`](LICENSE).
