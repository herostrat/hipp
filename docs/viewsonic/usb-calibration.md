# ViewSonic USB Calibration

## Overview

Normal controls use plain one-byte MCCS (Get/Set VCP). Manufacturer codes `E0`–`FE` are reused across four product-line maps, so select the map by model family before writing anything in that range: `XG*` uses XG, only `TD2465`/`TD2265` use TD touch, `VP*` uses ColorPro, and the remaining VG/VX/VA/TD16 names use the general map. Scaler calibration and identity reads use a separate custom DDC/CI channel: opcodes `0x90` (set) and `0x91` (get), documented for the Realtek USB hub only.

| Code | VG/VX | XG gaming | TD touch | VP ColorPro |
|---|---|---|---|---|
| `E3` | — | Response time | ECO mode | — |
| `E8` | — | PureXP / ClearView | — | Multi Picture (PIP/PBP) |
| `FA` | Audio input (Type C1/C2) | BFI | Touch disable | — |
| `E7` | HDR (off + 4 modes) | HDR (off + 3 modes) | — | — |

## Transport

| Channel | Device | Carries |
|---|---|---|
| Video cable | DDC/CI | Standard Get/Set VCP, capabilities string |
| USB hub | Realtek hub bridge `0BDA:1100` (HID) | Standard VCP via hub, capabilities string, custom `0x90`/`0x91` opcodes, model-name command, scaler/hub firmware update channel |

- Hub access is mediated by a local Realtek hub service. Calibration runs only over the USB hub; the video-cable path has Get/Set VCP and the capabilities string only.
- Separate hub firmware exists for VP2458, VP2768, VP2768-4K, VP2771, VP2775, VP2785, VP2785-2K, VP3481, VP3881 and VG2756-4K. These are the models on the Realtek hub path.

## Frame Format

Payload layout: length byte, opcode, command byte, parameters. The transport adds the DDC/CI header byte and checksum.

| Element | Value |
|---|---|
| Length | `0x80` OR `n`, where `n` is the number of bytes following the length byte |
| Opcode | `0x90` set, `0x91` get |
| Example | `82 91 01` — get current user colour mode |

Fixed-point values (matrix, gamma-related coefficients) are 2 bytes, low byte first. `ScalerType` `0` = RTD2525, `1` = RTD2797:

| Aspect | RTD2525 (`0`) | RTD2797 (`1`) |
|---|---|---|
| Sign | Bit 0 of byte 0; when set, value = −1 + fraction | Same |
| Fraction | Byte 1 = 2⁻¹…2⁻⁸ (8 bits) | Byte 1 = 2⁻¹…2⁻⁸ plus byte 0 bits 7–6 = 2⁻⁹, 2⁻¹⁰ (10 bits) |
| Range | [−1, 1), or [−4, 4) with the scale flag (value ÷ 4 before encoding) | Same |

- Matrix encoding: 9 coefficients row by row (18 bytes), without the scale flag. Subtract `1.0` from each diagonal entry first, so the matrix is sent as a difference from identity.

## Protocol Summary

| Cmd | Set (`0x90`) | Get (`0x91`) |
|---|---|---|
| `01` | User colour mode (100 ms) | Current user colour mode (11 ms) |
| `02` | Setup user calibration data (350 ms) | — |
| `03` | Gamma table (pre/post, per channel) | Gamma table |
| `04` | 3×3 matrix | Matrix (24 ms) |
| `10` | RGB pattern: mode, R, G, B | — |
| `20` | Preset colour additional matrix (CVD filter) | Same (25 ms) |
| `21` | Additional matrix on/off | Status (7 ms) |
| `22` | — | Panel default matrix (16 ms) |
| `40` | Calibration time | Calibration time per colour mode (12 ms) |
| `41`–`45` | — | Serial number, monitor name, panel name, firmware info, current input EDID (delays 18/18/26/24/100 ms; `45` takes a block index) |
| `70`/`72`/`73`/`74` | Uniformity: clear, setup (RGB gain grid), save, on/off | `74`: status (7 ms) |

- Colour mode (`90 01`): `83 90 01 <UserColorMode>` selects a user calibration slot; values are 1-based (`1`–`3` = Cal 1–Cal 3; link to the UI names is inferred).
- Calibration setup (`90 02`): `83 90 02 <value>`; `0` starts a calibration (slot select is followed by a 2 s wait), `0xFF` applies uploaded gamma/matrix data. No other values are used.
- Gamma (`90 03` / `91 03`): set `[0x80|(7+n)] 90 03 <gamma type> <colour type> <n> <offset lo> <offset hi> <n bytes>`; get `87 91 03 <GammaType> <ColorType> <n> <offset lo> <offset hi>`, reply length `n + 6`. Chunks carry a running byte offset; non-final chunks wait 100 ms, the final chunk waits 150 ms.
- Gamma types: `1`–`3` pre-gamma, `0xF1`–`0xF3` post-gamma. Curve points: pre 65 (RTD2525) / 129 (RTD2797); post 268 / 1091.
- Uniformity setup (`90 72`): `[0x80|(5+m)] 90 72 <colour mode> <m> <start point> <m bytes>`. Each grid point carries R, G and B as 13-bit `round((1 − gain) × 4095)` in 5 bytes; byte 0 holds bit 12 of R/G/B at `0x40`/`0x20`/`0x10`. One command carries 20 points. Grid modes: `0x303` = 3×3, `0x505` = 5×5, `0x703` = 7×3.
- CVD filter: commands `20`–`22` write/simulate a correction matrix for protanopia, deuteranopia, tritanopia and achromatopsia types. Works only in sRGB, Adobe RGB, EBU, SMPTE C, REC 709, DCI-P3 and Fogra modes, and only on RTD2525/RTD2797 scalers.

## Special Features

### ColorPro Wheel F6

VP2776 and VP2786-4K only. Poll VCP `F6` every 10 ms while the wheel is active:

| Test | Meaning |
|---|---|
| `F6 & 0x88` = `0x88` | Wheel active; `F6 & 7` is the event: `1` down, `2` up, `3` press, `4` second button |
| `F6 & 0x88` = `0x08` | Wheel attached but not started |
| `F6 & 0x88` = `0x00` | Wheel off |

- Start: write `F6 = (F6 & ~0xE0) | 0xE0` (sets bits 5–7), then poll every 100 ms for up to 10 s until bit 7 is set.
- Stop: clear bit 7 (`F6 & ~0x80`).

### Firmware Catalog

The firmware catalog groups per-model entries; entry file names identify the hardware components:

| Component | Known values | Role |
|---|---|---|
| Panel | LGD, BOE, INX, CSOT, SDC, HKC, BMS, PND, TPM340, QISDA | Panel identity for the firmware entry |
| Scaler | Realtek RTD2795T/QT, RTD2785T, RTD2738 | Scaler firmware target |
| USB hub chip | RTS5411, RTS5411S, RTS5450M | Hub firmware target |
| ODM / filename entries | Wistron (VP27xx/VP3881 hubs, VG2748N); Qisda (VG2240) | Scaler/ODM variant in catalog file names |
| Firmware entry | Per-model entry separating scaler and hub images | Select by model, panel, scaler and hub chip together |

### Built-in Capability Strings

- Built-in `vcp(...)` capability strings are stored per model (including TD2431, VP2466, VP2466-2K, VP2776T-2K, VP3256A-4K and VP3266-4K). Shared model entries use identical strings.
- A string lists supported VCP codes and, where present, the supported value subset, e.g. VG2756-2K: `DC(00 03 30 31 32 33 34 35 36 3E 80 81 82) E1(00 19 32 4B 64) E2 E3(00 01 02)`.
- XG272-2K-OLED example: `E6(00 01 FF) E7(00 01 02 03 04 FF) DC(00 30 33 3F 40 41 80 81 FF) EE(...) FA(01 02 FF)`.
- XG251G, XG270QG, XG271QG and XG321UG have an empty built-in `vcp()` string. For these models there is no fallback; use the monitor's own capabilities string.

### Colorimeter

The optional ColorPro Wheel colorimeter talks over USB `0543:A018` (CP2112 HID-to-SMBus bridge); it does not access monitor registers.

### Other host functions

- A window-layout utility reads only EDID/model through the video-port interface; it performs no VCP access.
- Firmware update uses the hub firmware path for scaler/hub ISP and requires an authentication code; treat as destructive and never reproduce.

## Safety and Caveats

| Operation | Effect | Handling |
|---|---|---|
| `91:xx` gets | Read calibration and identity data | Safe reads |
| `90:01`, `90:02` | Select calibration slot, start/apply calibration | Only inside an intentional calibration flow |
| `90:02`, `90:03`, `90:04`, `90:20`, `90:40`, `90:70`, `90:72`, `90:73` | Overwrite factory or user calibration tables in the scaler | Never write outside intentional recalibration with backup/restore data |
| `90:01`, `90:10`, `90:21`, `90:74` | Select calibration slot, show RGB test pattern, toggle CVD matrix, uniformity on/off | Disruptive calibration-flow controls; do not call generically |
| Standard VCP `04`/`05`/`08` | Factory resets (luminance, colour) | Never write |
| Scaler/hub firmware update over USB | ISP flashing of scaler or hub | Never reproduce; wrong panel/scaler/hub image is unsafe |

- Disruptive standard codes: `60` input select, general `65` display mode, VP `AA` rotation, XG `E5`/`E6`/`ED` refresh and VRR, VP `E8` multi picture (risk recorded as reversible in the catalog), VP `F3` PIP/PBP setup, TD `FA` touch disable.
- `E3`, `E8` and `FA` mean different things per product line. Confirm the family map before writing any `E0`–`FE` code.
- Custom `0x90`/`0x91` calibration is defined for the USB hub path (`0BDA:1100`) only. Do not assume it works over the video cable.
- Wheel `F6`: use only the start/stop bit operations above, and only on VP2776 / VP2786-4K.
