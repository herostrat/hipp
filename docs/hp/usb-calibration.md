# HP USB calibration protocol

Developer reference for the USB side of HP hardware calibration. Three transports all terminate on the scaler's DDC/CI slave `0x6E`. Every path here writes calibration tables to the scaler or erases calibration flash; treat it as write-only and hazardous.

Model selection: HP Z25xs G3 / Z27xs G3 with a Genesys hub use transport B and also drive Realtek SDR calibration over transport C; OMEN 32 OLED uses the HDR path; if no Genesys hub matches, the host tries the Realtek HID bridge. Each path first reads the monitor serial number over its own channel and compares it with the selected target serial number.

## Transport summary

| Transport | Bridge | Host API | Requests | Frame |
|---|---|---|---|---|
| A | Realtek HID-to-I²C bridge `0BDA:1100` | HID reports | output/input report | DDC/CI, XOR |
| B | Genesys USB hub | hub control pipe | `0x7C` out / `0x7F` in | DDC/CI, XOR |
| C | Genesys USB hub | hub control pipe | `0xAB` out / `0xAA` in, `wValue 0x616E` | `F9` carrier, additive sum |

## Transport A: Realtek HID-to-I²C bridge

The bridge enumerates as VID `0BDA`, PID `1100`. The host lists HID devices, opens each entry, and checks the monitor serial number before use (`F1 E0 A0`). Before every transfer it configures the bridge for slave `0x6E`, one memory-address byte and speed index 1:

| Call | Purpose |
|---|---|
| `RH_HidI2CConfig(dev, 0x6E, 1, 1)` | store slave address, speed, memory-address length |
| `RH_HidI2CWrite(dev, 0x51, frame[2..], len-2)` | write the DDC/CI frame body to register `0x51` |
| `RH_HidI2CRead(dev, 0x51, rx, 64)` | read the reply; host drops the first 2 bytes and waits 500 ms |

The memory address `0x51` is the DDC/CI source byte. The host strips `6E 51` from the frame, and the bridge sends them as I²C slave address and register address. A read also sends `51` first.

### Setup packet

Native limits: write ≤ 128 bytes, read 1–192 bytes, 5000 ms HID lock timeout. The bridge builds an 11-byte setup block. Bytes 0–7 are a USB vendor setup packet; bytes 8–10 carry the I²C configuration.

| Setup byte | 0 | 1 | 2–5 | 6–7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|
| USB field | `bmRequestType` | `bRequest` | `wValue`, `wIndex` | `wLength` | — | — | — |
| Value | `40` | `C6` write / `D6` read | memory address, 32-bit LE (`51 00 00 00`) | length, 16-bit LE | slave (`6E`) | speed (`01`) | `0x80` OR address-length (`81`) |

A non-HID bridge class sends the same block as real control transfers (`40 F6` I²C config with no data, `40 C6` write, `C0 D6` read). Over HID the direction byte stays `40`. `RH_HidI2CRead2` accepts up to five address bytes and then uses byte 7 as the fifth.

### Repeated-start caveat

The host API has no stop or restart flag: none of `RH_HidI2CConfig`, `RH_HidI2CWrite`, `RH_HidI2CRead` and `RH_HidI2CRead2` exposes one, and byte 10 always carries `0x80 | address-length`, so `0x80` is not a per-transfer flag. The bridge firmware decides whether a read is `S 6E 51 Sr 6F … P` or `S 6E 51 P S 6F … P`. This is decided by bridge firmware and cannot be determined from the host side. A DDC/CI reply does not depend on it: the scaler answers a read from `6F` either way. The host retries a failed send-and-read three times.

### DDC/CI frame

`[6E] 51 <80+n> <opcode> <payload…> <chk>`, where `n` is the length of opcode plus payload and `chk` is the XOR over `6E 51 <80+n> <opcode> <payload…>`.

## Transport B: Genesys hub vendor requests

The same DDC/CI frames and XOR checksum as transport A, sent through the hub control pipe:

| Direction | bmRequestType | bRequest | wValue | wIndex | Data |
|---|---|---|---|---|---|
| out | `0x40` | `0x7C` | `0` | `0` | whole frame, starting with `6E` |
| in | `0xC0` | `0x7F` | `1` | `0` | 64 bytes; host drops 3 bytes |

## Command tables

Opcodes `01`/`03` are standard Get/Set VCP. `F0` (write) and `F1` (read) are non-MCCS DDC/CI opcodes, not VCP codes. Reply offsets count after the dropped header bytes; words are big-endian.

| Function | Opcode + payload | Reply / note |
|---|---|---|
| model name | `03 F5 8D i`, then `01 F5`, i = 0…9 | 4 ASCII characters at `rx[4..7]` |
| full-range RGB | `03 E0 02 01` | `E0` subcode `02` = ForceFullRange |
| get panel luminance | `F1 10` | word at `rx[0..1]` |
| set panel luminance | `F0 10 hi lo` | |
| native performance | `F0 08` | colour processing off |
| save to NVRAM | `F0 02` | |
| luminance range | `F1 0A` | min `rx[0..1]`, max `rx[2..3]`; min ≤ 0 is treated as 26, max capped at 235 |
| internal pattern | `F0 B4 e` | on/off |
| show colour | `F0 B5 R G B` | 600 ms wait |
| upload 3×3 matrix | `F0 18` + 9 words | |
| MStar calibration flow | `F0 37 00` | name only; no other MStar code path |
| measurement | `F1 3E colorIndex patternIndex` | X, Y, Z as 24-bit BE ÷ 1024 |
| upload LUT | `F0 <type> <color> <k> <offset hi lo> <k bytes>` | type `32` pre-LUT, `30` post-LUT; 2048 bytes per channel, chunks k ≤ 40 |
| preset read/write | `F1 E0 <item>` / `F0 E0 <item> <data>` | items below |

### Preset items (`E0` group)

| Item | Meaning | Data |
|---|---|---|
| `01` | colour-space preset | 0–6; 4000 ms wait |
| `02` | white point xy | read 2 words ÷ 1000; write x, y, u′, v′ |
| `03` | gamma | byte = gamma × 10 |
| `04` | primaries | read 6 words; write Rx Ry Gx Gy Bx By and six u′v′ values × 1000 |
| `05` | colour-space name | 22 ASCII bytes; read returns 28 |
| `06` | preset number | 0–6; 4000 ms |
| `07` | calibrated luminance | |
| `08` | target luminance | |
| `0A` | preset count | |
| `A0` | serial number | 10 ASCII bytes; 4000 ms |

## OMEN HDR path

The OMEN 32 OLED HDR path runs on transport B with the same frames, XOR checksum and `0x7C`/`0x7F` requests. It uses no `F9` traffic. Open reads only the model name (`F5 8D i` loop) and assumes a 0–500 cd/m² luminance range without reading limits.

| Function | Opcode + payload | Wait |
|---|---|---|
| HDR run on/off | `F0 E0 22 e` | 5000 ms |
| HDR demo mode | `F0 E0 20 e` | 5000 ms |
| colour bypass | `F0 08` | 5000 ms |
| internal pattern | `F0 B6 e pattern` | 5000 ms |
| show HDR colour | `F0 B7 R G B` (three words) | 1000 ms |
| panel luminance | `F0 10 hi lo` | 500 ms |
| upload HDR panel gamma | `F0 E0 24 channel k offset_hi offset_lo <k/2 words>` | 500 ms |
| upload HDR panel info | `F0 E0 21` + ten uint32 LE | 500 ms |
| save HDR adjustment | `F0 E0 23` | 5000 ms |
| max HDR backlight | `F0 E0 28 e` | 5000 ms |
| recall colour settings | `F0 E0 29` | 5000 ms |

HDR panel gamma is 2048 bytes per channel 0–2, k ≤ 40, offset = chunk × 40. HDR panel info carries min and max luminance × 10000, then R, G, B and white point x, y × 10000 (D65 `3127`/`3290`). The flow measures, computes, uploads gamma per channel, uploads panel info with measured primaries, saves (`E0 23`), toggles demo mode, shows the internal pattern, uploads panel info a second time and saves again; it ends with pattern off, demo off, max backlight off and HDR run off.

## Transport C: Genesys hub (Realtek calibration protocol)

Transport C uses the Genesys hub with different vendor requests: out `0x40` / `0xAB`, in `0xC0` / `0xAA`, both `wValue 0x616E`, `wIndex 0`; the in transfer is 40 bytes. The hub firmware gives `wValue` its meaning. `0x616E` is `(61 << 8) | 6E`, most likely "slave `6E`, register byte `61`": the packet starts with the length byte and carries no `6E` or source byte, so the byte in front of it must come from the hub. On the bus this would be `[6E] 61 <80+n> 03 F9 <sub> … <sum>`. Source byte `61` instead of `51` would let the scaler tell the calibration channel from normal DDC/CI, which also fits the different checksum. This cannot be confirmed without the hub firmware.

### Packet and replies

- Packet: `<80+n> <payload, n bytes> <sum>`, `sum` = byte sum mod 256 over the length byte and the payload. No `6E`/`51` bytes and no XOR.
- Every payload starts with `03 F9 <sub>`: Set-VCP opcode with VCP code `F9` as carrier. `F9` is a Realtek calibration channel on these monitors.
- Reply: `[1] & 0x7F` length, `[3]` status, data from `[5]`.

| Status | Meaning |
|---|---|
| 0 | OK |
| 1 | FW command not supported |
| 2 | FW erase error |
| 3 | checksum error |
| 4 | calibration table unready |

Timing: 300 ms before each send and before reading; poll the reply up to 6 times at 500 ms while the status byte is non-zero; send up to 6 times. Chunk size is 128 − 18 = 110 bytes; the post-gamma upload uses 46.

### Subcommands

| `sub` | Function | Payload after `03 F9` |
|---|---|---|
| `02` | reset backlight | — |
| `19` | pattern generator on/off | `e` |
| `1A` | local dimming on/off | `e` |
| `20` | show pattern / measure | R, G, B as words |
| `30` | upload post-gamma table | `preset channel offset_hi offset_lo data…` |
| `31` | upload colour matrix | `preset 00` + 18 bytes |
| `32` | upload pre-gamma/EOTF table | `preset 00 offset_hi offset_lo data…` |
| `40` | calibration targets | `preset gamutIndex` + 6 float32 primaries + `gammaIndex targetCTIndex` + 2 float32 white point + brightness word + preset name |
| `41` | store verification results | `preset index_hi index_lo R G B` + Sx, Sy, Lv, ΔE00 as float32 |
| `42` | final backlight | `preset hi lo` |
| `43` | backlight | `hi lo` |
| `50` | read calibration parameters | `preset index`; 8 items for presets ≤ 3, else 10 (gamma, colour temperature, gamut, white point, primaries as float32) |
| `5D` / `5F` | authorization read / send (`5F` sends challenge, `5D` reads key blob) | see below |
| `7D` | erase calibration flash of a preset | `preset` |
| `7E` | table checksum check | `preset type checksum`; type 0 post-gamma, 1 EOTF, 2 matrix |
| `80` | calibration mode on/off | `status` (1 start, 0 end) |
| `81` / `82` | firmware / panel info | panel bit depth, HDR flag, version / width, height, front, back |
| `F0` | set PCM | `preset 00 01 00`; constants, switch the preset's input-gamma → matrix → output-gamma block on |
| `F1 41` | write preset metadata | `preset item data`; item `02` = timestamp, also completion flag and name |
| `F1 50` | read device info | `01` serial, `02` model name, `03` preset count |
| `F1 51` | read preset name | `preset 00` |

The calibration order is: `80 01` → `81`/`82` → start → authorization → `1A 00` → `02` → `7D` erase → `40` → `F1 41 … 02` → `19 01`; then measure → `31` matrix → `32` EOTF → `F0` → `30` post-gamma (each followed by `7E`) → luminance → `F1 41` name/completion → verification → `41`; end with `80 00`, `19 00`.

## Calibration authorization

The exchange is a challenge/response between host and scaler:

| Step | Action |
|---|---|
| 1 | generate a 20-byte challenge from the firmware version (`F9 81` reply) and host randomness |
| 2 | send `03 F9 5F` + challenge, receive 20 bytes |
| 3 | send `03 F9 5D`, receive a key blob |
| 4 | store 4 blob bytes and a 20-byte host constant |
| 5 | accept if SHA-1 over 4 bytes (two challenge, two response bytes) matches 11 response bytes, a two-byte check yields `'G'` or `'N'`, and SHA-1 of the stored 4 bytes equals the host constant |

What it protects: it is a licence check on the host side that unlocks the table functions of the calibration library, which only work after a successful authorization. The direction is fixed: the host sends a challenge and the scaler must compute the SHA-1 response, so the exchange authenticates the scaler to the host. The scaler cannot tell an authorized host from any other host; at most it could require that `5F`/`5D` happened in the session, which anyone can satisfy. The later frames carry no authentication data, and `80`, `81`, `82` run before the exchange in every session. Whether the firmware blocks `7D`/`3x` without a prior `5F`/`5D` is unknown, and it would not be protection either way. Transports A and B upload matrix and LUTs (`F0 18`, `F0 30`/`32`) without any authorization.

## Destructive and never-write operations

| Operation | Effect |
|---|---|
| `F9 7D` | erase calibration flash of a preset |
| `F9 30`, `31`, `32` | overwrite post-gamma, matrix and EOTF tables |
| `F9 40`, `41`, `42`, `43`, `F0` | calibration targets, results, backlight, PCM |
| HDR `F0 E0 21`, `23`, `24` | panel info, save, gamma |
| `F0 02` | save to NVRAM |
| `F0 18`, `F0 30`/`32` | matrix and LUT uploads |
| USB hub firmware | reflash of the hub |

## Safety

- Treat every path here as write-only: even the "read" commands carry writes to the scaler, and table reads are gated by authorization. Never send `7D`, `3x`, `F0 02`, the HDR saves or any LUT/matrix upload to real hardware; they overwrite calibration memory, and `7D` erases it.
- Only operate on the monitor identified by serial number, and only after explicit approval, with target identity, baseline, requested value, restore value and recovery procedure documented.
- Read-only DDC/CI queries on advertised codes are the only safe operations; do not invent subcodes that the capabilities string does not list.
