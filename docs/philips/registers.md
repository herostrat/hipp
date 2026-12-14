# Philips

## Identification

- EDID manufacturer ID: `PHL`.
- Applies to Philips/Evnia monitors. The registers belong to the same TPV family as AOC, but the blocks differ; select by EDID ID, not by family membership.
- The capabilities string defines what is offered: only advertised codes and advertised values are used. `F7` from the capabilities string selects the `A5` PIP/PBP mode set, and the last value of `DC(...)` selects the SmartImage table.

## Registers

### SmartImage (DC)

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| DC | SmartImage | rw | Table selected by the LAST value of caps `DC(...)`: E1 (default), E2, E3 or E4. That marker value is never written. Only advertised values. |

- E1 (office/consumer): 00 Off, 01 Office, 02 Photo, 03 Movie, 05 Game, 08 Economy, 0B LowBlue, 0E EasyRead, 1F SmartUniformity, 50 D-mode.
- E2 (gaming): 00 Standard, 01 FPS, 03 Movie, 04 Game1, 05 Game2, 06 Racing, 07 RTS, 08 Economy, 0B LowBlue, 0E EasyRead, 0F Xbox, 10 Off, 11 Console, 1F SmartUniformity, 50 D-mode.
- E3: 00 Standard, 01 Internet, 05 Game, 0B LowBlue, 0E EasyRead.
- E4 (medical/clinical): 00 Off, 01 Text, 02 Level1, 03 Video, 04 Standard, 05 sRGB image, 07 Clinical D-image.

### PIP/PBP and input

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| 60 | Input / PIP-PBP Sub Input | rw | Low byte main input: 01 VGA1, 02 D-Sub, 03 DVI, 0F DP1, 10 DP2, 11 HDMI1, 12 HDMI2, 13 HDMI3, 15 USB-C1, 16 USB-C2. High byte sub input: 21–23 HDMI1–3, 24 DVI, 2F DP1, 30 DP2, 31–32 VGA1–2, 35–36 USB-C1–2. Keep the low byte when changing the sub input. |
| A5 | PIP/PBP Mode | rw | 0 Off, 256 PIP, 512 PBP1, 1024 PBP2, 2048 PBP3; only modes allowed by F7 |
| EC | PIP Size / Position | rw | Low byte size: 1 Small, 2 Medium, 3 Large. High byte position: 1 Top Right, 2 Bottom Right, 3 Top Left, 4 Bottom Left. Only while A5 is PIP/PBP. |
| F6 | PIP/PBP Swap | action | Write 1; only while A5 is PIP/PBP |
| F7 | PIP/PBP Support Type | ro | 2 PBP1, 3 PBP1–2, 4 PBP1–3, 64 PIP, 66 PIP+PBP1, 67 PIP+PBP1–2, 68 PIP+PBP1–3; taken from capabilities |
| A4 | Window Mask Control | action | 0xFFFF Show all windows, 0x0000 Hide. Only 0xFFFF is written, after every A5/60 change; enum member 0x88 is unused. |

### Color, power and OSD

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| 14 | Color Preset | rw | 1 sRGB, 2 Native, 4 5000K, 5 6500K, 6 7500K, 7 8200K, 8 9300K, 10 11500K, 11 User1; 16/18/1A gains apply to User1 |
| 72 | Gamma | rw | 80 1.8, 100 2.0, 120 2.2, 140 2.4, 160 2.6; encoding value=(gamma−1)×100 |
| 86 | Picture Format | rw | 1 1:1, 2 4:3, 4 16:9, 8 Wide, 33 Movie1, 34 Movie2 |
| 92 | Black Level | rw | MCCS TV black level; range from the monitor's maximum |
| 8D | Audio Mute | rw | 1 Mute on, 2 Mute off |
| D6 | Power Mode | rw | 1 On, 4 Off with recovery, 5 Off; can turn the monitor off |
| CC | OSD Language | rw | MCCS language list; 0xEF Indonesian |
| AA | Orientation | ro | 1 0°, 2 90°, 3 180°, 4 270°, 255 Not reported |
| 04 | Restore Factory Defaults | wo | Destructive; waits 8 s after the write |
| 0E | Clock | rw | Analog (VGA) input only |
| 20 | H Position | rw | Analog (VGA) input only |
| 30 | V Position | rw | Analog (VGA) input only |
| 3E | Phase | rw | Analog (VGA) input only |

### Manufacturer registers

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| E9 | Resolution Notifier | rw | 0 Off, 2 On |
| ED | Input Auto Source | rw | 0 Off, 1 On |
| F2 | Power LED | rw | 0–4 brightness steps |
| F8 | HDR (enum only) | unknown | Never used; on AOC F8 is the F8E1 page prefix |

## Model selection

Single vendor layer for all `PHL` displays; no model layers exist. Model differences come from the capabilities string (advertised codes and values, `F7` PIP/PBP support, `DC` table marker) and from per-model support flags for USB DDC and firmware update.

## Quirks and safety

- Only advertised values should be written. PIP/PBP writes bypass the advertised-value check.
- The last `DC` capabilities value is a table marker, not a mode; never write it. Unknown marker means E1.
- `A5` is restricted by `F7`; an unknown `F7` is treated as `0x42` (66, PIP+PBP1).
- PIP/PBP write order: A5, wait 100 ms, EC, wait 100 ms, 60 (main low byte, sub high byte), wait 100 ms, A4=0xFFFF.
- `60` high byte is the sub-window input; preserve the low byte when changing it.
- `A4` is only ever written as 0xFFFF after an A5/60 change; 0x88 is not a wire value.
- `04` restore defaults needs an 8 s wait; `D6` can switch the monitor off.
- `72` uses value=(gamma−1)×100; `86` uses vendor labels Movie1/Movie2 at 33/34.
- `F8` HDR is enum-only and unused. No extended F8E1/E2A0 item is defined in this register set.
- USB DDC and firmware-update support flags exist per model; firmware update must never be used.
