# ZOWIE XL-K profile format

ZOWIE XL-K models (`XL2411K`, `XL2436K`, `XL2540K`, `XL2540KE`, `XL2546K`,
`XL2566K`, `XL2731K`, `XL2746K`) store and exchange settings as `.mccs`
profile files.

## File container

- Outer format: Qt `qCompress` — 4-byte big-endian uncompressed length followed by a zlib stream.
- Inside is JSON with fields `mode` (for example `mode_3`), `model`, and `vcp_list`.
- `vcp_list` is a semicolon-separated list of `HEX_CODE:DECIMAL_VALUE` pairs, for example `DC:24;D9:25;...`.
- `mode_3` defines 23 `SaveCode` entries in write order; older profiles may contain `F5` and `F9` even though newer schemas removed them from the save list. Import still writes them when the profile contains them and the model lists them.

## Profile application flow

1. Identify the monitor and capabilities; `E8` reports the XSS command version (`0x0100` = new model, allows `F3` values above 4).
2. Blank the picture with `F6 = 1`.
3. Select the Gamer slot with `DC = 0x18`/`0x19`/`0x1A` (Gamer1–3).
4. Write every code in `SaveCode` order: profile value if present, otherwise schema default; `NA` entries are skipped; codes absent from the model schema are skipped.
5. Restore `F6 = 0` and wait before continuing.
6. Confirm with `D9 = 0x18`/`0x19`/`0x1A` to save into the slot, or cancel by restoring only `DC` to the previous mode. Written settings are not rolled back on cancel.
7. The S Switch reaches the same slots through `ED` (`24`/`25`/`26` = sync Gamer1–3); `ED` writes overwrite the S Switch slot.

## Write timing

The model schema carries per-code delays in milliseconds; the host sequence uses fixed waits after writes:

| Code | Wait |
|---|---:|
| `86` | 2000 ms |
| `DC` | 1000 ms |
| `72` | 150 ms |
| `7A`, `D5`, `F6` | 100 ms |
| `4D`–`4F` | 200 ms |
| after `F6 = 0` | 2000 ms |

Each write is retried up to 3 times, followed by a read-back with up to 4 attempts, 100 ms apart.

## Safety

- `D2` can overwrite the monitor serial number; never write it.
- `D9` and `ED` overwrite stored Gamer slots; never write without explicit user approval.
- `F6 = 1` blanks the picture; always restore `F6 = 0`.
- `E7 = 1` is written around the capabilities request on XL-K models; do not imitate this on other vendors.
- `F3` values above 4 are only accepted when `E8` reports `0x0100`.
