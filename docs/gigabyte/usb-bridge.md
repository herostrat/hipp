# Gigabyte / AORUS USB Bridge

## Overview

All paths carry DDC/CI payloads. The USB bridge in the monitor tunnels raw DDC/CI to address `0x6E`; gaming functions use VCP `E0` plus a sub-code byte. The `E0` layout is stable across models, with later models adding sub-codes. The model entry for `GBTxxxx` supplies `hdmi_flag` (direct vs bridge-only), `DDC_TYPE`, the AORUS/Gigabyte picture-mode flag and the paged-layout flag; never select a path from the name alone.

| Path | Addressing | Use |
|---|---|---|
| USB bridge (in monitor) | `E0` + sub-code | Every model; only path for bridge-only models (FI/FV families, FO48U, G24F/G27F/G27Q/G32QC, M27/M28/M32/M34) |
| Video cable, direct | One-byte `E1`–`FE` | Models flagged for direct DDC/CI; meaning partly depends on per-model `DDC_TYPE` |
| Video cable, paged | `F8` page select, then `E1`–`FD` | AORUS ELITE FO27Q28G, FO27Q24G, FO32U24G, FO27Q54G |

## Transport

| Bridge | USB VID:PID | Access method |
|---|---|---|
| VIA Labs | `2109:8883`, `2109:8886`, `2109:8884` | Vendor HID/control transfers; variant framing below |
| Realtek | `0BDA:1100` | HID I2C write/read |
| Genesys | `05E3:0F01` | WinUSB vendor control transfers: write `0x40`, request `0x7C`; read `0xC0`, request `0x7F`, `wValue 1`, after 150 ms |

- Genesys hub-port scan also accepts `05E3:0610` and `057E:200C` at full speed.
- The VIA variant may place `0x6E` in a 40-byte vendor control buffer (`bmRequestType 0x40`, `bRequest 0xB2`, length 40).
- Plain one-byte `E0` get/set cannot encode a sub-code. Use raw I2C writes to write address `0x37`, through the bridge or on the monitor DDC bus. Whether the bridge firmware forwards raw `E0` sub-code frames on every model is unconfirmed; the bridge path is the documented route.

## Frame Format

| Operation | Bytes after `0x6E` |
|---|---|
| Set `E0` | `51 85 03 E0 <sub> <hi> <lo> <chk>` |
| Get `E0` | `51 83 01 E0 <sub> <chk>` |
| Set standard MCCS | `51 84 03 <vcp> <hi> <lo> <chk>` for VCP `10`, `12`, `62`, `87` |
| Multi-byte `E0` | Same `E0` header with 2–4 value bytes: Dashboard pushes `1A`–`21`, `4A`; gaming timer set `26` |
| Crosshair upload | `51 A2 03 E0 36 ...` (see Custom Crosshair) |

- Checksum: XOR of all bytes from `0x51` through the last value byte on the normal/Realtek path; address byte `0x6E` is excluded, e.g. `51 85 03 E0 0C 00 01` → checksum `3A`.
- The VIA 40-byte variant includes `6E` at the buffer start. Whether the bridge firmware recomputes the checksum is unresolved.

## Protocol Summary

| Sub-codes | Functions |
|---|---|
| `02`–`0D` | Black Equalizer, colour temperature, user R/G/B (`04`–`06`), gamma, colour vibrance, overdrive, Aim Stabilizer, low blue light, FreeSync, super resolution |
| `0E`–`15` | PIP/PBP mode, input select, display/audio switch, PIP size and location |
| `18`–`21`, `40`–`48`, `4A`, `55`–`5D` | Dashboard overlay: on/off, location, sensor value pushes, title visibility, N/A markers |
| `22`–`2B` | Refresh-rate display, gaming timer, counter, info location |
| `2C`–`35` | Picture mode, input select, audio input, OSD transparency/time, LED indicator, quick-switch keys |
| `36`, `37` | Custom crosshair upload, crosshair select |
| `38`–`3F`, `49` | Firmware version (read), Eagle Eye, OSD size, Flash Bang, Night Vision |
| `4C`, `50`–`54`, `64`, `65` | Picture reset, status words, Stop ISP, HDR status, Stop DDC, SoC number, picture single reset |
| `5F`–`63` | Virtual OSD joystick: centre, up, down, right, left |
| `69`–`6C` | KVM B/C select and per-port KVM input |
| `6E`–`84` | Local dimming, overclock, light/colour/dark enhance, 6-axis hue/saturation (`73`–`7E`), panel usage time, pixel clean (`80`/`81`), AOCS (`82`/`83`), rotate |
| `85`–`87` | Active noise cancelling, noise cancelling level, mic position |

| Sub-code | Notable values |
|---|---|
| `02` Black Equalizer | `0`–`20` (CV27Q: `0`–`15`) |
| `03` Colour temperature | 3-preset: `0` cool, `1` normal, `2` warm; 4-preset: `0` cool, `1` natural, `2` normal, `3` warm |
| `07` Gamma | `1`–`5` (labels 1.8/2.0/2.2/2.4/2.6 on some models) |
| `08` Colour Vibrance | `0`–`20` |
| `09` Overdrive | Default: `0` off, `1` smart OD, `2` picture quality, `3` balanced, `4` speed; model variants override |
| `0B` Low Blue Light | `0`–`10` |
| `0D` Super Resolution | `0`–`4` |
| `31` LED indicator | `0` on, `1` off, `2` standby on |

Picture mode (`E0/2C`) depends on the model flag:

| Flag | Values |
|---|---|
| Gigabyte | `0` Standard, `1` FPS, `2` RTS/RPG, `3` Movie, `4` Reader, `5` sRGB, `6`–`8` Custom 1–3 |
| AORUS | `0` Standard, `1` AORUS, `2` FPS, `3` RTS/RPG, `4` Movie, `5` Reader, `6` sRGB, `7`–`9` Custom 1–3 |

## Special Features

### Direct VCP vs USB Bridge

- Bridge path: `E0` is a selector only; a complete command always includes the sub-code byte. Crosshair upload exists only on this path.
- Direct path: one-byte codes `E1`–`FE`. Shared codes are ambiguous without the model entry and `DDC_TYPE`: `EB` user red / refresh-rate display, `ED` user blue / FreeSync / counter on-off, `EE` low blue light / counter value, `EF` crosshair / picture reset, `F1` Eagle Eye / Night Vision / overclock, `F9` timer direction (write) / firmware version (read), `FB` timer value / local dimming.

| Function | `DDC_TYPE` 0, 3, 4, 6 | `DDC_TYPE` 1, 2 | `DDC_TYPE` 5 |
|---|---|---|---|
| FreeSync | `E6` | `ED` | `ED` |
| Refresh-rate display | `FC` | `EB` | `FC` |
| Crosshair | `FE` | `EF` | `FE` |

- Direct `F1` uses read-modify-write bit masks. Eagle Eye uses bit 0, Night Vision bit 8, overclock the remaining bits. Masks written as hex (`0x11111110`, `0x11111011`) clear bits belonging to other `F1` functions, including overclock.

### Paged F8 Layout

- Paged models use `F8` as page selector (pages `0`/`1`/`2`), not as LED indicator. Write `F8 = page`, wait 200 ms, then access `E1`–`FD`; restore page `0` afterwards. Every paged access, including reads, starts with the `F8` write.
- Read `E1` on page `0` first. DDC version 3 moves Eagle Eye to page 2 `FB` and privacy alert to page 2 `FD`; earlier versions keep Eagle Eye at page 0 `F1` and privacy alert at page 1 `F1`.
- In the non-paged direct layout, `F8` is the LED indicator (`0` on, `1` off, `2` standby on). Determine the layout before writing `F8`.

| Page | Content |
|---|---|
| `0` | Classic set: Aim Stabilizer, Black EQ, overdrive, picture mode, FreeSync, crosshair, input select, Eagle Eye, OSD time/transparency, quick switch, gaming timer, info location |
| `1` | HUD switch and capture/display window, overlay transparency, AI sensor, adaptive light, privacy alert, eye-care reminder, OLED auto-awake/care/pixel clean/static control/pixel shift, APL stabilize, sub-logo dim, corner dim |
| `2` | `E1` crosshair colour adapt / Night Vision v2; on DDC v3 also `FB` Eagle Eye and `FD` privacy alert |

### Custom Crosshair

Package file (5192 bytes):

| Offset | Content |
|---|---|
| `0`–`5` | Magic `@JIMMY` |
| `6` | User slot: `Cross1` = `0`, `Cross2` = `1`, `Cross3` = `2` |
| `7` | Colour index `0`–`15`; values above `15` are rejected on import |
| `8`–`5191` | 72×72 pixels, one byte each (`0` transparent, `1` set) |

- Packing: 24 blocks of 216 bits (three rows per block). Each block becomes 54 nibbles; every 6 nibbles are written as 3 bytes in reverse order, giving 27 bytes per block.
- Upload frame: `51 A2 03 E0 36 <slot> 18 <block 0-23> <colour_index> <27 bytes>` (36 bytes after `0x6E`, 37 with address; the remaining bytes of the 40-byte VIA buffer are not specified). `0x18` is the block count; `slot` is `Crosshair_Index − 2`. Wait 350 ms after each block. The checksum is left to the transport.
- Colour palette by index: `0` #000000, `1` #C0C0C0, `2` #800000, `3` #800080, `4` #008000, `5` #808000, `6` #000080, `7` #008080, `8` #808080, `9` #FFFFFF, `10` #FF0000, `11` #FF00FF, `12` #00FF00 (default), `13` #FFFF00, `14` #0000FF, `15` #00FFFF.
- Select the stored crosshair with `E0/37`: `0` off, `1`–`4` types 1–4.

## Safety and Caveats

| Sub-code | Effect | Handling |
|---|---|---|
| `4C` | Picture reset (`1`), write-only | Destructive; do not write generically |
| `52` | Stop ISP (`1`) | Firmware-update control; never write |
| `54` | Stop DDC (`0x0010`, payload `00 10`) | Firmware-update control; never write |
| `65` | Picture single reset | Destructive; do not write generically |
| `64` | SoC number | Read-only use; also used by firmware-flash flow, never write |
| `7F` | Panel usage time | Read only; never write |
| `81` | Pixel clean count/time | Read only; never write |
| `80` = `2`, `82` = `2` | Pixel clean execute, AOCS execute | Disruptive OLED care cycles; intentional use only |
| `5F`–`63` | Virtual OSD joystick presses | Disruptive; opens/moves the OSD |
| `69`–`6C` | KVM select and KVM input (`6A` is read-only enable/status) | Disruptive writes; moves the USB upstream port and switches input |

- Disruptive toggles: `0C` FreeSync (panel may blank), `0E`–`10` PIP/PBP, `2D` input select, `6F` overclock.
- Flash Bang `3B`–`3F`: Realtek bridge only, unknown effect. Do not write.
- Dashboard pushes `1A`–`21` and `4A` carry sensor values, not settings. Do not reuse them as generic raw `E0` sends.
- Overdrive `09` lists vary by model. Do not assume the default list.
- Direct-path shared codes `EB`, `ED`, `EE`, `EF`, `F1`, `F9`, `FB`: do not write without confirmed model entry and `DDC_TYPE`. In particular, direct `EF = 1` is picture reset on all types while crosshair type 1 also uses value 1 on types 1/2; never use direct `EF = 1` as crosshair without confirmed model/firmware. On Genesys, the KVM-C setter writes `E0/6B` instead of `E0/6C`.
