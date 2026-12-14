# ASUS

## Identification

- EDID manufacturer ID: `AUS`.
- `EF` current value `0x1A` or in `55-58`, `66-69`, `77-7A`, `88-8B`, `99-9C`, `A0-A3`, `B1-B4`, `C2-C5`, `D3-D6`, `E4-E7`, `F5-F8` identifies an ASUS display; `EF` is read-only.
- `EF` maximum: high byte = ASUS VCP version, low byte = revision.
- VCP version 2 changes meanings: `E1` = power saving (`EE` on older firmware), ASCR moves to `FD` bit 1 (`E1` on older firmware), HDR moves to `E2` (`F8` on older firmware), and `F9` screen move is written only on version 2.
- Firmware version: `FF`, read-only.
- Family is selected from the model name; see Model selection.

## Registers

### Vendor-specific

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `15` | M-Model color data (ProArt) | `rw` | `0100` MacBook default, `0101` MacBook Pro M1, `0102` M2, `0103` M3, `0104` M4, `0105` M5, `0200` iPhone default, `0201` iPhone 16, `0202` iPhone 17, `0203` iPhone 18, `0300` iPad default |
| `4B` | Triple Mode | `unknown` | Vendor-API only; never write |
| `59` | Red Color Augmentation | `rw` | High byte, OSD value = raw x10 |
| `5A` | Yellow Color Augmentation | `rw` | High byte, OSD value = raw x10 |
| `5B` | Green Color Augmentation | `rw` | High byte, OSD value = raw x10 |
| `5D` | Blue Color Augmentation | `rw` | High byte, OSD value = raw x10 |
| `6B` | Backlight Level (White) | `rw` | Vendor-API only |
| `79` | Self-calibration MCU firmware version | `ro` | |
| `7A` | Self-calibration targets (ProArt) | `rw` | Bitmask: `01` sRGB, `02` Adobe RGB, `04` Rec.2020, `08` DCI-P3, `10` DICOM, `20` Rec.709, `40` HDR PQ, `80` HDR HLG; collides with 3D mode on AirVision |
| `7B` | Self-calibration routine (ProArt) | `rw` | `00` Off, `01` Single, `02` Daily, `03` Every 7 days, `04` Every 14 days, `05` Every 28 days |
| `7D` | Self-calibration start (ProArt) | `action` | `00` Off, `01` Start with warm-up, `02` Start without warm-up; rewrites calibration data; on AirVision = screen distance; destructive |
| `7E` | Self-calibration system date | `rw` | Bits `[4:0]` day, `[8:5]` month, `[15:9]` years since 2000 |
| `7F` | Self-calibration system clock | `rw` | Bits `[5:0]` minute, `[10:6]` hour |
| `80` | Self-calibration appointment date | `rw` | Same layout as `7E` |
| `81` | Self-calibration appointment clock | `rw` | Same layout as `7F` |
| `B3` | Rapid rendering / ComfortRate | `rw` | `00` Off, `10` Native, `11` FreeSync Premium Pro, `12` up to 240 Hz, `13` up to 120 Hz; MainStream ComfortRate: `00` Off, `01`-max levels |
| `C5` | Rapid rendering (newer FW) / OLED anti-flicker | `rw` | OLED anti-flicker: `00` Off, `01` On; low byte `FE` = unsupported, use `B3` |
| `D3` | Aspect Control | `unknown` | Vendor-API only; never write |
| `E0` | Overdrive / Trace Free | `rw` | Reported max `05` scale x20, max `0A` scale x10 |
| `E1` | Power Saving / ASCR | `rw` | Selected by `EF` maximum high byte: `00`/`01` ASCR (`00` Off, `01` On); `02` power saving (`00` Standard/Performance, `01` Power Saving) |
| `E2` | HDR Mode (Gaming, VCP v2) | `rw` | Gaming/Esport, `EF` version 2 only; older firmware uses `F8`; `01` HDR10 Cinema, `02` HDR10 Gaming, `03` HDR10 Console, `04` HDR10 400 True Black, `05` Dolby Vision Bright, `06` Dolby Vision Dark, `07` Dolby Vision Gaming, `08` HDR 500 on VG/PG/XG and Dolby Vision Software on PA, `09` HDR 600; only advertised values; never write |
| `E3` | ProArt preset / crosshair | `rw` | Series-dependent; see Family-dependent registers |
| `E4` | Input range / GamePlus timer | `rw` | Series-dependent; see Family-dependent registers |
| `E5` | Shadow boost / dynamic dimming | `rw` | Shadow Boost: `00` Off, `01-03` levels, `04` Dynamic; ProArt Dynamic Dimming: `00` Off, `01-05` levels |
| `E6` | Blue light filter | `rw` | `00` Off, `01`-max |
| `E7` | Display Alignment | `rw` | `00` Off, `01` On |
| `E9` | OSD Timeout / Transparency | `rw` | Low byte timeout (s), high byte transparency |
| `EA` | FPS Counter | `rw` | `00` Off, `01` Numerical, `02` Bar graph |
| `EB` | Easy OSD (remote OSD keys) | `action` | `00` Close, `01` Show menu, `02` Up, `03` Down, `04` Right, `05` Left, `06` Enter, `07` Back; navigates the OSD like key presses, can change any setting |
| `EC` | Reset Mode | `wo` | `01` Current Mode, `FF` All Modes; destructive |
| `ED` | Proximity Sensor | `rw` | Low byte distance: `00` Off, `01` 120 cm, `02` 90 cm, `03` 60 cm, `FF` Tailored; high byte screen-off delay (min); turns the screen off |
| `EE` | ELMB / Power Saving (older VCP) | `unknown` | Older layout can use `EE` for power saving; ELMB or power saving unresolved per model; never write |
| `EF` | ASUS Identification | `ro` | Current: recognized values (see Identification); maximum: high byte VCP version, low byte revision; never write |
| `F2` | Aura / Dual Display / Black level | `rw` | Series-dependent; see Family-dependent registers; never write without the series |
| `F3` | KVM upstream sources | `rw` | High byte KVM upstream 1 source, low byte KVM upstream 2 source; `00` Auto, otherwise input code; moves keyboard/mouse |
| `F4` | PIP/PBP Mode | `rw` | `00` Off, `01` PIP top-right, `02` PIP top-left, `03` PIP bottom-right, `04` PIP bottom-left, `05` PBP equal, `06` PBP left large, `07` PBP right large, `08` 2x2, `09` 3 windows left large, `0A` 3 windows right large |
| `F7` | PIP Size / Sound Source | `rw` | Low byte size: `00` Off, `01` Small, `02` Medium, `03` Large; high byte sound source code; low byte only, only while `F4` is a PIP mode |
| `F8` | Pixel-Cleaning Reminder / PIP-PBP Colour / HDR | `rw` | OLED pixel-cleaning reminder; ProArt PIP/PBP colour; HDR mode when `EF` version < 2; meaning depends on model, active feature and `EF` version; never write |
| `F9` | OLED screen move | `rw` | Writes only on `EF` version 2 |
| `FB` | Shortcut Keys | `rw` | High byte key 1 code, low byte key 2 code |
| `FC` | System bitfield | `rw` | Bit 0 power LED, bit 1 power-key lock, bit 2 key lock, bit 3 sound mute, bit 4 input auto detection; read-modify-write one bit at a time; bits 1-2 can lock the OSD buttons |
| `FD` | Feature bitfield (series) | `rw` | Series-dependent; bit 1 ASCR on VCP v2, bit 4 OLED pixel cleaning, bit 8 Frame Rate Boost (bit 11 on names containing `_D`, bit 8 otherwise; bit 8 also Uniformity on some series); other bits: 0 VRR/HDR preview, 2 preset lock or Sniper, 3 OLED dimming or screen recenter, 5 brightness boost or OLED logo detection, 6 OLED uniform brightness or overclocking, 7 OLED clear pixel or screen protection, 9 AI GameVisual, 10 AI MOBA map helper, 11 OLED taskbar detection, 12 OLED boundary detection, 13 OLED outer dimming, 14 OLED global dimming; read-modify-write one bit at a time; bit 4 blanks the screen for minutes |
| `FF` | Firmware version | `ro` | |

### Standard-address overrides

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `14` | Color Temperature | `rw` | `03` 4000K, `04` 5000K, `05` 6500K, `06` 7500K, `07` 8200K, `08` 9300K, `09` 10000K, `0B` User |
| `5C` | Cyan Color Augmentation | `rw` | Packed bytes: low byte Value, high byte Physical |
| `5E` | Magenta Color Augmentation | `rw` | Packed bytes: low byte Value, high byte Physical |
| `60` | Input Source (low byte) | `rw` | `01` VGA, `0F` DP-1, `10` DP-2, `11` HDMI-1, `12` HDMI-2, `13` HDMI-3, `15` TB-1, `16` TB-2, `1A` USB-C-1, `1B` USB-C-2, `1E` SDI-1, `1F` SDI-2; disruptive |
| `72` | Gamma | `rw` | High byte (or plain read <= `FF`): high byte `(gamma-1) x 100`; `50` = 1.8, `64` = 2.0, `78` = 2.2, `8C` = 2.4, `A0` = 2.6 |
| `87` | Sharpness | `rw` | OSD-scaled: x10 when reported max <= 10 |
| `9B` | Six-Axis Hue: Red | `rw` | Packed bytes: low byte Value, high byte Physical |
| `9C` | Six-Axis Hue: Yellow | `rw` | Packed bytes: low byte Value, high byte Physical |
| `9D` | Six-Axis Hue: Green | `rw` | Packed bytes: low byte Value, high byte Physical |
| `9E` | Six-Axis Hue: Cyan | `rw` | Packed bytes: low byte Value, high byte Physical |
| `9F` | Six-Axis Hue: Blue | `rw` | Packed bytes: low byte Value, high byte Physical |
| `A0` | Six-Axis Hue: Magenta | `rw` | Packed bytes: low byte Value, high byte Physical |
| `C0` | Display Usage Time | `ro` | Hours |
| `D6` | Power Mode | `ro` | Read-only on ASUS; never write |
| `DC` | Splendid / GameVisual | `rw` | Series-dependent; see Family-dependent registers; only advertised values |

### Family-dependent registers

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `0F` | ProArt Dial Control Mode | `wo` | `0101` PC Control; disruptive; never write |
| `DC` | GameVisual (Gaming) | `rw` | `01` Cinema, `02` Scenery, `03` sRGB, `04` User, `05` Racing, `06` RTS/RPG, `07` FPS, `08` MOBA, `09` Night Vision, `0A` sRGB Calibration; series must be known, only advertised values |
| `DC` | Splendid (MainStream/Portable) | `rw` | `01` Theater, `02` Scenery, `03` sRGB, `04` Standard, `05` Game, `06` Night View, `07` Reading, `08` Darkroom, `09` User; series must be known, only advertised values |
| `DC` | GameVisual (Esport) | `rw` | `04` User Mode 1, `08` MOBA, `0A` sRGB Cal., `0B` FPS 1, `0C` FPS 2, `0D` FPS 3, `12` User Mode 2, `13` User Mode 3; series must be known, only advertised values |
| `E3` | ProArt preset | `rw` | `01FF` Native, `05FF` sRGB, `08FF` AdobeRGB, `09FF` Rec.2020, `0AFF` DCI-P3, `0BFF` DICOM, `0EFF` Rec.709, `0F00` HDR PQ DCI 0, `0F01` HDR PQ DCI 1, `0F02` HDR PQ DCI 2, `1000` HDR PQ BT.2020 0, `1001` HDR PQ BT.2020 1, `1002` HDR PQ BT.2020 2, `11FF` HDR HLG BT.2100, `12FF` HDR HLG DCI, `1300` HDR Dolby Vision, `1400` HDR 0, `1401` HDR 1, `1402` HDR 2, `16FF` User Mode 1, `17FF` User Mode 2, `1EFF` User Mode 3, `1FFF` Display P3, `20FF` M-Model P3; series must be known |
| `E3` | GamePlus crosshair (Gaming/MainStream/Portable/Esport) | `rw` | `00` Off, `01` Red point, `02` Green point, `03` Red dial, `04` Green dial, `05` Red crosshair, `06` Green crosshair, `07` Blue dot, `08` Green dot, `09` Blue target, `0A` Green target, `0B` Blue crosshair, `0C` Green crosshair; series must be known |
| `E4` | Input Range (ProArt) | `rw` | `00` Auto, `01` Full, `02` Limited 16-235, `03` Limited 16-254, `04` SDI Full; series must be known |
| `E4` | GamePlus timer (Gaming/Esport/MainStream/Portable) | `rw` | `00` Off, `01` 30, `02` 40, `03` 50, `04` 60, `05` 90; unit unresolved (minutes vs seconds); series must be known |
| `F2` | Aura lighting (Gaming) | `rw` | Low byte Aura mode: `00` Off, `01` Aura Sync, `02` Rainbow, `03` Color Cycle, `04` Static, `05` Breathing, `06` Strobing; high byte Aura color: `00` Off, `01` Red, `02` Green, `03` Blue, `04` Cyan, `05` Magenta, `06` Yellow; never write without the series |
| `F2` | Dual Display (Portable) | `rw` | Low byte mode: `01` Mirroring, `02` Expansion, `03` Sequence, `04` Alone (USB-C-1 + USB-C-2), `05` Alone (USB-C-1 + HDMI), `06` Alone (USB-C-2 + HDMI); high byte screen role code; never write without the series |
| `F2` | Black level (ProArt) | `rw` | Black level in OSD units; x10 when reported max `00-63` (0-99); never write without the series |

## Model selection

- Strip a leading size prefix matching `^[0-9]+\.\s*`; match the model name
  case-insensitively (ASCII) on its first two letters: `vg`/`pg`/`xg` = Gaming,
  `pa`/`pq` = ProArt, `mb`/`mq`/`mp` = Portable,
  `vx`/`vp`/`vy`/`vz`/`vu`/`va`/`vt`/`be`/`c1`/`c2` = MainStream.
- Names containing `_d` or `gcd01` (case-insensitive) = Gaming, regardless of prefix.
- Esport (Ace) is selected when the name contains one of these case-sensitive strings: `XG259QNSR`, `PG259QWS`,
  `XG259QWPG`, `XG259QDPG`, `XG259QDNS`, `XG248QSG`, `XG259QNGR`, `XG259QWPGE`,
  `XG259QWS`. These names take the Esport layer instead of Gaming and must not contain
  `_d`, `gcd01`, `r1`, `benq`, `generic` or `alb` (case-insensitive).
- No family layer when the lower-cased name contains `r1` (Glasses), `benq` or
  `generic` (not ASUS), or `alb` (LightBar), or is <= 4 characters long; the `_d`/
  `gcd01` Gaming rule above is the exception.
- `MQ149CD` is a model layer: `^(?:ASUS +)?MQ149CD$` (case-insensitive); it also
  matches Portable (`mq`) and adds no register overrides.
- ProArt uses `E3` presets instead of `DC`; ProArt also has the `0F` dial register
  and the self-calibration registers `79`-`81`.

## Quirks and safety

- Never write `EF`, `D6` (read-only by override), or the forbidden registers `E2`,
  `EE`, `4B`, `D3`, `F8`, `0F`.
- `E2`/`F8` HDR, `E1`/`EE` power saving, ASCR (`FD` bit 1 vs `E1`) and `F9` writes
  depend on the `EF` VCP version; read `EF` maximum before interpreting them.
  `E1` format is selected by the `EF` maximum high byte (`00`/`01` vs `02`).
- Series-dependent codes `DC`, `E3`, `E4`, `F2` and `FD`: determine the series
  first; the same address changes a different setting on another line. Never write
  `F2` without the series. Write only advertised `DC`/`E2` values.
- Packed-byte registers: read-modify-write, preserving the other byte. Split-byte
  codes `59-5E` and `9B-A0` are written as a non-zero high byte first (`high<<8`),
  then the low byte; for hue codes `9B-A0` the low byte is not re-sent.
- `FC` and `FD` are bitfields: read-modify-write one bit at a time. `FC` bits 1-2
  can lock the OSD buttons; `FD` bit 4 (OLED pixel cleaning) blanks the screen
  for minutes.
- Destructive/disruptive writes: `EC` reset, `7D` self-calibration start,
  `EB` remote OSD keys, `ED` proximity sensor (screen off), `B3`/`C5` refresh-rate
  and anti-flicker changes, `F3` KVM source switch, `F4` PIP/PBP mode switch.
- `F7` size applies only while `F4` is a PIP mode. `C5` low byte `FE` means
  unsupported: use `B3`. `E4` timer unit is unresolved; do not assume minutes or
  seconds. `7A`/`7D` meanings collide with AirVision codes.
