# ASUS vendor API and accessories

Non-MCCS functions and accessory-specific capabilities of the ASUS vendor
interface.

## Model-name families

The vendor API computes a product line from the lower-cased model name:

| Order | Model-name test | Product line |
|---:|---|---|
| 1 | contains `_d` or `gcd01` | Gaming |
| 2 | contains `r1` | Glasses |
| 3 | contains `benq` or `generic` | none / not ASUS |
| 4 | contains `alb` | LightBar |
| 5 | contains one of `XG259QNSR`, `PG259QWS`, `XG259QWPG`, `XG259QDPG`, `XG259QDNS`, `XG248QSG`, `XG259QNGR`, `XG259QWPGE`, `XG259QWS` | Esport (Ace) |
| 6 | after digits/dot/space, first two letters `mb`, `mq`, `mp` | Portable |
| 7 | first two letters `vx`, `vp`, `vy`, `vz`, `vu`, `va`, `vt`, `be`, `c1`, `c2` | MainStream |
| 8 | first two letters `pa`, `pq` | ProArt |
| 9 | first two letters `vg`, `pg`, `xg` | Gaming |
| 10 | anything else, or names shorter than 5 characters | none |

Accessory product lines (`Glasses`, `LightBar`, `Dock`, `Peripheral`) have no
register table of their own.

## Accessory and non-DDC controls

The vendor API exposes these codes only for specific accessories or product
lines; they are not part of the generic MCCS catalog:

| Code | Function | Scope / meaning |
|---|---|---|
| `21`–`2F` | Position sensor tilt/height/distance and saved position | Position-sensor stands; `2F = 1` saves the current position; tilt is a signed low byte |
| `45`, `47` | OLED protection intensity / motion sensitivity | Applicable OLED models |
| `49` | Colour weakness | API only |
| `4B` | Triple mode | API only |
| `67`–`69` | Levelling controls | Position-sensor / stand models |
| `6B` | Backlight level (white) | API only |
| `7A`–`7E` | 3D mode, IPD, screen size and distance | AirVision / 3D models; collide with ProArt self-calibration codes |
| `83`, `85`, `89` | Tint, 3D effect, simulated screen size | AirVision / 3D models |
| `D3` | Aspect control | API only |
| `D5` | Battery level | Portable models |
| `D8`, `D9` | USB power delivery in/out | Portable models |
| `EE` | ELMB / power saving on older firmware | Conflicts with power saving on older firmware |

## ProArt self-calibration

ProArt models add self-calibration controls:

| Code | Function |
|---|---|
| `79` | Self-calibration MCU firmware version (`ro`) |
| `7A` | Target bitmask: `01` sRGB, `02` AdobeRGB, `04` Rec.2020, `08` DCI-P3, `10` DICOM, `20` Rec.709, `40` HDR PQ, `80` HDR HLG |
| `7B` | Routine: `00` Off, `01` Single, `02` Daily, `03` every 7 days, `04` every 14 days, `05` every 28 days |
| `7D` | Start: `00` Off, `01` start with warm-up, `02` start without warm-up (destructive) |
| `7E`/`7F` | System date/clock: date `[4:0]` day, `[8:5]` month, `[15:9]` years since 2000; clock `[5:0]` minute, `[10:6]` hour |
| `80`/`81` | Appointment date/clock (same layout as `7E`/`7F`) |
| `0F` | ProArt dial handover: write `0x0101` to give control to the PC (write-only) |

## Host-side features

- Async/capability data is derived from capabilities-string keys and subkeys; there is no per-model register table.
- `EF` maximum high byte carries the ASUS VCP version, low byte the revision; version 2 switches `E1`/`EE`, `E1`/`FD bit1`, `E2`/`F8` and enables `F9` writes.
- ProArt HDR presets (`E3`) occupy `0F00`–`1402`; the low byte selects variants and is partly inferred.
