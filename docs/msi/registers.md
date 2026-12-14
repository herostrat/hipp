# MSI

## Identification

- EDID manufacturer ID: `MSI`.
- DDC/CI carries standard MCCS codes only. No MSI-specific VCP manufacturer code has a known meaning.
- Novatek-based units report `model(FALCON)` in the capabilities string; `FALCON` names the scaler firmware, not a brand. Some units return malformed capabilities without `model()`.
- Product codes: 5218 MAG341CQ, 15575 MPG271QX OLED, 16296 MPG 491CQP, 19369 PRO MP2412, 20657 MD272XP, 36034 G274QPF E2.

## Registers

### DDC/CI VCP deviations

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| 14 | Color Preset (FALCON) | rw | Read-side labels: 1 sRGB, 4 5000K, 5 6500K, 6 7500K, 7 Custom, 10 11500K, 11 User1. Write→read numbering differs: 04→06 (7500K), 05→05 (6500K), 06→0A (11500K), 07→01 (sRGB), 08→04 (5000K), 0A→0B (User1), 0B→07 (Custom); writes 01–03/0C read 0x44. Capabilities list the read side, so write verification always fails. Writing 16/18/1A switches the read value to 07. Only on model(FALCON) units. Never write. |
| DC | Picture Mode (FALCON) | wo | Writes switch modes (0x0E dims, 0x0F restores); a read always returns 02. Value names unknown. Never write. |
| B2 | Flat Panel Sub-Pixel Layout | ro | Reports RGB vertical stripe on a QD-OLED panel; not reliable |
| B6 | Display Technology Type | ro | Reports LCD on a QD-OLED panel; not reliable |
| FD | Manufacturer Code FD | unknown | Advertised by G274QPF E2 in malformed capabilities; direct read blocked; never write |
| FF | Manufacturer Code FF (FALCON) | unknown | Advertised by MPG271QX OLED; meaning unknown; direct read blocked; never write |

These VCP quirks apply only to the listed models. Standard VCPs on other MSI monitors follow MCCS.

### USB HID (outside DDC/CI)

Settings beyond MCCS are carried on USB HID `1462:3fa4`, not on DDC/CI. HID codes and values are unrelated to VCP numbers.

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| 1462:3fa4 | USB HID transport | rw | HID interface 0, report 0x01, 64-byte interrupt endpoints; requires the USB-B upstream cable |
| `58<code5>` / `5b<code5><value>` | HID frame | rw | Get/set ASCII frames terminated by `\r`; ack `5600+`, unsupported `56006` |
| 00140 | Model index | ro | Selects the per-model HID feature table; also identifies the monitor |
| 00150 | Board/UART version | ro | `Vnn`; changes with firmware |
| 00120 | Current picture mode | status | Index into the per-model game-mode + pro-mode list |
| 00170 | Current refresh rate | status | Decimal Hz |
| 00200 / 00300 | Game mode / Pro mode | rw | Per-model mode lists |
| 00220 | Response time | rw | 0 Normal, 1 Fast, 2 Fastest |
| 00400 / 00410 / 00420 | Brightness / Contrast / Sharpness | rw | Brightness and contrast 0–100; sharpness 0–5 |
| 00430 | Color temperature | rw | 0 Cool, 1 Normal, 2 Warm, 3 Custom; PS341WU uses Kelvin values |
| 00500 / 00600 | Input / PIP-PBP mode | rw | Input is disruptive; PIP/PBP mode is disruptive |
| 00840 | Factory reset | wo | Destructive; never write |
| 00870 | Speaker volume | rw | 0–100, offset-char encoding |
| 008>0 | KVM | rw | 0 Auto, 1 Upstream, 2 Type-C; Type-C moves the HID device to the other host |
| 00;10 | Panel protect | action | Starts the OLED panel refresh; the screen stays dark for minutes |

Codes are written as offset characters (`'0'+n`), not hex only: values above 15 appear as `@`, `A`, `B`, `D`, `E`, so `008;0` and `008B0` are different codes. RGB lighting uses separate HID reports 0x71/0x72.

## Model selection

The vendor layer maps product codes to names. Two model layers add DDC/CI details: G274QPF E2 (36034) advertises `FD`, and MPG271QX OLED (15575) carries the FALCON `14`/`DC`/`B2`/`B6`/`FF` entries. On the HID channel, model index `00140` (plus board version `00150`) selects the per-model table. Business MD/PS models are absent from the gaming HID model enum; they report `00140`/`00150` too, so do not assume the gaming per-model table applies without checking the index. Some models use alternate USB IDs `1462:3fa3`, `0416:5020` or `1038:1126` (scaler framing not established).

## Quirks and safety

- DDC/CI: never write 14, DC, FD or FF. 14 uses different write and read numbering; DC is write-only and always reads 02; B2/B6 misreport QD-OLED panels.
- Capabilities may need dynamic sleep disabled because of fragment echo. G274QPF E2 capabilities are malformed and cannot be parsed by some clients.
- HID is a separate channel: VCP numbers in the DDC/CI table do not apply to HID codes.
- HID reads are not automatically safe. Reading `0040:` stops the MPG 491CQP HID interface until a power cycle; reading `00960` disconnects USB on the 491CQP. Never scan the code space.
- HID writes: `00280` (Adaptive-Sync) and `002:0` (screen size) can hang the monitor or kill the USB interface on some models; an out-of-list `00800` (language) value can damage some models; `00840` is factory reset; `008>0` = Type-C moves the HID device to the other host; `00;10` starts panel protect; `001q` overwrites the whole state.
- The firmware does not check values against the model's supported list. Firmware/ISP update paths must never be used.
