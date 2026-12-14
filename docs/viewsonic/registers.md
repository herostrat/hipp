# ViewSonic

## Identification

- EDID manufacturer: `VSC`. Selection is by EDID model name (case-insensitive, optional `ViewSonic ` prefix); no product-code matching.
- Families:
  - General: `VG*`, `VX*`, `VA*`, `TD16*`, plus exact `TD2231`, `TD2431`.
  - XG: `XG*`.
  - TD touch: exact `TD2465`, `TD2265` only.
  - ColorPro: `VP*`.
- Model layers: `XG250`, `XG340C-2K` (ClearView), `XG270` (Hertz Limiter), `VP2776`, `VP2786-4K` (ColorPro Wheel).

## Registers

### General (VG / VX / VA, TD16, TD2231, TD2431)

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `04` | Restore Factory Defaults | `wo` | Direct read blocked; never write |
| `14` | Color Temperature | `rw` | Union list (per-model subset): `00` Off, `01` sRGB, `02` Panel Default, `04` Warm, `05` Native, `06` Cool, `08` Bluish, `0B` User, `0C` USER 2, `0D` USER 3, `11` REC 709, `12` DICOM SIM, `13` DCI-P3, `15` CAL 1, `16` CAL 2, `17` CAL 3, `1B` D63, `1C` HDR, `1D` HDR_M, `1E` HDR_H |
| `2B,33` | Power Indicator / Video Signal Auto Detect | `rw` | `00` Unsupported, `01` Off, `02` On (each) |
| `35` | Intelligent Sensing Information | `ro` | Presence-sensor information |
| `60` | Input Source | `rw` | `01` D-Sub 1, `0F` DisplayPort 1, `11` HDMI 1, `12` HDMI 2, `15` DisplayPort 4 (miniDP), `17` Type C1, `18` Type C2, `20` Type C1 + C2 |
| `61` | Signal Source List | `ro` | — |
| `65` | Display Mode | `rw` | `01` Mirror, `02` Extend, `03` Full Screen Mode, `04` Dual Source Mode (dual-input portable models) |
| `6A` | MIC NR Effect | `rw` | `00` Unsupported, `01` Off, `02` On |
| `8D` | Audio / MIC Mute | `rw` | `01` Mute audio, `02` Un-mute audio, `03` Mute MIC and audio, `04` Un-mute MIC and mute audio, `05` Mute MIC and un-mute audio, `06` Un-mute MIC and un-mute audio |
| `A9` | Moving Picture Response Time | `rw` | `00` Unsupported, `01` Off, `02` On |
| `DC` | Display Application | `rw` | `00` Off, `03` Movie, `05` Game, `30` FPS1, `31` FPS2, `32` RTS, `33` MOBA, `34` Web, `35` Text, `36` MAC, `37` Designer CAD/CAM, `38` Designer Animation, `39` Designer Video Edit, `3A` Retro, `3B` Photographer, `3C` Landscape, `3D` Portrait, `3E` Mono, `80` Custom1, `81` Custom2, `82` Custom3 |
| `E0` | Black Stabilization | `rw` | `00-0A` = levels 0-10 |
| `E1` | Advanced DCR | `rw` | `00` Off, `19` Level 1, `32` Level 2, `4B` Level 3, `64` Level 4 |
| `E2` | Blue Light Filter | `rw` | Range `0` to the maximum from the Get VCP reply; no fixed value list |
| `E7` | HDR | `rw` | `00` Off, `01` Display HDR, `02` Cinematic HDR, `03` Gameplay HDR, `04` HDR10 |
| `EC` | Battery Information | `ro` | `00` Not charging, `01` Charging (portable VG16 models) |
| `F5` | Energy Saving | `rw` | `00` Unsupported, `01` Off, `02` On |
| `FA` | Audio Input | `rw` | `01` Type C1, `02` Type C2 (USB-C models) |

### XG

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `14` | Color Temperature | `rw` | `01` sRGB, `04` Warm, `05` Native, `06` Cool, `08` Bluish, `0B` Full Color Control |
| `60` | Input Source | `rw` | No fixed list; per-model capabilities subset |
| `72` | Gamma | `rw` | `50` 1.8, `64` 2.0, `78` 2.2, `8C` 2.4, `A0` 2.6, `B4` 2.8 (gamma = 1 + value/100) |
| `87` | Sharpness | `rw` | `00` 0, `19` 25, `32` 50, `4B` 75, `64` 100 |
| `DC` | Mode | `rw` | `00` Standard, `30` FPS, `33` MOBA, `3F` Realistic, `40` Vibrant, `41` Console, `80` Custom1, `81` Custom2 |
| `E0` | Black Stabilization | `rw` | — |
| `E1` | Advanced DCR | `rw` | — |
| `E2` | Blue Light Filter | `rw` | Range `0` to monitor maximum |
| `E3` | Response Time | `rw` | `00` Standard, `01` Fast, `02` Faster, `03` Ultra Fast, `04` Fastest |
| `E5` | Hertz Limiter | `rw` | `00` Native, `01` 60 Hz, `02` 100 Hz, `03` 144 Hz, `04` 165 Hz, `05` 240 Hz (`04` = 180 Hz on XG270) |
| `E6` | VRR | `rw` | `00` Off, `01` On |
| `E7` | HDR | `rw` | `00` Off, `01` Display HDR, `02` Cinematic HDR, `03` Gameplay HDR |
| `E8` | PureXP | `rw` | `00` Off, `01` Light, `02` Normal, `03` Extreme, `04` Ultra (XG250, XG340C-2K: ClearView instead, see Model layers) |
| `E9` | NightView | `rw` | `00` Off, `01` On |
| `EA` | ScopeView | `rw` | `00` Off, `01` On |
| `ED` | Adaptive Sync | `rw` | `00` Off, `01` On (XG270QC, XG320U, XG340C-2K: FreeSync Premium Pro) |
| `EE` | RGB lighting | `rw` | `00` Disable, `01` Single Red, `02` Single Dark Green, `03` Single Blue, `04` Single ICE Blue, `05` Single Auto, `06` Breath Red, `07` Breath Dark Green, `08` Breath Blue, `09` Breath ICE Blue, `10` Breath Auto (XG272-2K-OLED; `01-10` BCD-like) |
| `FA` | BFI | `rw` | `01` Off, `02` On |

### TD (TD2465, TD2265)

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `04` | Memory Recall | `wo` | Direct read blocked; never write |
| `14` | Color Temperature | `rw` | `01` sRGB, `04` Warm, `05` Native, `06` Cool, `08` Bluish, `0B` User |
| `21` | Color Space | `rw` | `01` Auto, `02` RGB (0-255), `03` RGB (16-235), `04` YCC (0-255), `05` YCC (16-235) |
| `25` | Response Time | `rw` | `01` Standard, `02` Advanced, `03` Ultra Fast |
| `27,7D,7F` | Resolution Notice / Auto Power Off / Boot Up Screen | `rw` | Each `01` Off, `02` On |
| `2B` | Power Indicator | `rw` | `01` Off, `02` On |
| `DA` | Overscan | `rw` | `00` Off, `02` On |
| `DB` | Aspect Ratio | `rw` | `01` Full Screen, `02` 4:3 |
| `E3` | ECO Mode | `rw` | `00` Standard, `01` Optimize, `02` Conserve |
| `F7` | Sleep | `rw` | `00` Off, `1E` 30 mins, `2D` 45 mins, `3C` 60 mins, `78` 120 mins |
| `FA` | Touch Disable | `rw` | `01` Off, `02` On |
| `FB,FC,FD,FE` | Single Point / Glove / Water Resistant / Pen Touch | `rw` | Each `01` Off, `02` On |

### ColorPro (VP)

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `04` | Restore Factory Defaults | `wo` | Direct read blocked; never write |
| `05` | Restore Factory Luminance | `wo` | Direct read blocked; never write |
| `08` | Restore Factory Color Defaults | `wo` | Direct read blocked; never write |
| `14` | Color Temperature | `rw` | Union list (per-model subset): `00` Off, `01` sRGB, `02` Panel Default, `03` CT 4500, `04` Warm, `05` Native, `06` Cool, `08` Bluish, `0B` User, `0C` USER 2, `0D` USER 3, `0E` Adobe RGB, `0F` EBU, `10` SMPTE C, `11` REC 709, `12` DICOM SIM, `13` DCI-P3, `14` REC2020, `15` CAL 1, `16` CAL 2, `17` CAL 3, `1A` Soft Proofing, `1B` D63, `1C` HDR, `1D` HDR_M, `1E` HDR_H |
| `2B` | Power Indicator | `rw` | `00` Unsupported, `01` Off, `02` On |
| `33` | Video Signal Auto Detect | `rw` | `00` Unsupported, `01` Off, `02` On |
| `60` | Input Source | `rw` | `01` D-Sub 1, `0F` DisplayPort 1, `10` DisplayPort 2, `11` HDMI 1, `12` HDMI 2, `13` HDMI 3, `14` DisplayPort 3, `15` DisplayPort 4 (miniDP), `16` DisplayPort 5 (miniDP), `17` Type C1, `18` Type C2, `19` Thunderbolt 1, `1A` Thunderbolt 2, `1B` Thunderbolt 3 |
| `61` | Signal Source List | `ro` | — |
| `72` | Gamma | `rw` | `00` 1.0, `28` 1.4, `3C` 1.6, `50` 1.8, `64` 2.0, `78` 2.2, `87` 2.35, `8C` 2.4, `A0` 2.6, `B4` 2.8, `FE` Color Mode Gamma (gamma = 1 + value/100) |
| `8D` | Audio / MIC Mute | `rw` | `00` Unsupported, `01` Mute audio, `02` Un-mute audio, `03` Mute MIC and audio, `04` Un-mute MIC and mute audio, `05` Mute MIC and un-mute audio, `06` Un-mute MIC and un-mute audio |
| `96` | PIP Sub Window Position | `rw` | — |
| `97` | PIP Sub Window Size | `rw` | — |
| `AA` | Screen Orientation | `rw` | `00` Unsupported, `01` 0 deg, `02` 90 deg, `03` 180 deg, `04` 270 deg |
| `DC` | Display Application | `rw` | `00` Off, `03` Movie, `30` FPS1, `31` FPS2, `32` RTS, `33` MOBA, `34` Web, `35` Text, `36` MAC, `37` Designer CAD/CAM, `38` Designer Animation, `39` Designer Video Edit, `3A` Retro, `3B` Photographer, `3C` Landscape, `3D` Portrait, `3E` Mono, `42` Clarity Boost, `43` Magnifier, `80` Custom1, `81` Custom2, `82` Custom3 |
| `DD` | Color Temperature (new OSD) | `rw` | `01` Default, `02` D40, `03` D50, `04` D63, `05` D65, `06` D75, `07` D82, `08` D93, `09` D100, `0A` D115 |
| `E2` | Blue Light Filter | `rw` | Range `0` to monitor maximum |
| `E8` | Multi Picture | `rw` | `00` Unsupported, `01` Multi Picture Off, `02` PIP, `03` PBP Left-Right, `04` PBP Up-Down, `05` QUAD Window, `06` off, `07` 2x, `08` 4x |
| `F3` | PBP/PIP Setup | `rw` | `00` sub main, `01` sub 1, `02` sub 2, `03` sub 3 |
| `F5` | Energy Saving | `rw` | `00` Unsupported, `01` Off, `02` On |

### Model layers

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `E8` | ClearView (XG250, XG340C-2K) | `rw` | Replaces the XG PureXP table on these models; no level list |
| `E5` | Hertz Limiter (XG270) | `rw` | `00` Native, `01` 60 Hz, `02` 100 Hz, `03` 144 Hz, `04` 180 Hz, `05` 240 Hz |
| `F6` | ColorPro Wheel control/status (VP2776, VP2786-4K) | `rw` | Bits0-2 event (`01` Down, `02` Up, `03` Press, `04` Second button), bit3 wheel attached, bit7 wheel active. Start: set bits5-7 (`F6` OR `0xE0`), then poll until bit7 set. Stop: clear bit7 |

### Custom DDC/CI (`90` set / `91` get, USB hub only)

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `90:01-04,10,20,21,40` | Set user colour mode/calibration/gamma/matrix, RGB test pattern, CVD matrix+status, calibration time | `wo` | Scaler calibration payloads; matrix and gamma are 2-byte fixed-point, low byte first; never write |
| `90:70,72-74` | Uniformity clear / setup / save / on-off | `wo` | RGB gain-grid payloads; never write |
| `91:01,03,04,20-22,40-45,74` | Get colour mode / gamma / matrix / CVD + panel matrix / calibration time / serial / name / panel / firmware / source EDID / uniformity status | `ro` | Read replies only; do not publish returned serials |

## Model selection

| Family / layer | Match | Differences |
|---|---|---|
| General | `VG*`, `VX*`, `VA*`, `TD16*`, exact `TD2231`, `TD2431` | 67 named models with per-model capability subsets; `14`, `60`, `DC` lists above are unions, each model offers only its advertised subset and `FF` in a capability list marks a disabled function |
| XG | `XG*` | 12 named models: XG250, XG251G, XG270, XG270Q, XG270QC, XG270QG, XG271QG, XG320Q, XG320U, XG321UG, XG340C-2K, XG272-2K-OLED. XG251G, XG270QG, XG271QG, XG321UG have an empty stored `vcp()` list; use the monitor's own capability string |
| TD | Exact `TD2465`, `TD2265` | TD2465/TD2265 use the TD map only; `TD2231`/`TD2431` use the general map |
| ColorPro | `VP*` | 43 named VP models with per-model capability subsets (same union/subset rule as general) |
| ClearView layer | Exact `XG250`, `XG340C-2K` | `E8` = ClearView; the XG PureXP level table does not apply |
| XG270 layer | Exact `XG270` | `E5` value `04` = 180 Hz instead of 165 Hz |
| Wheel layer | Exact `VP2776`, `VP2786-4K` | `F6` ColorPro Wheel register present only on these models |

## Quirks and safety

- Reads of `E0-FF` require capabilities advertisement. Select the family map from the model name before any `E0-FE` write: addresses are reused across families (`E3` XG Response Time vs TD ECO Mode; `E8` XG PureXP/ClearView vs VP Multi Picture; `FA` general Audio Input vs XG BFI vs TD Touch Disable; `E7` HDR values differ, general has `04` HDR10, XG stops at `03`).
- `14`, `60`, and `DC` value tables differ per family; within a family each model offers only the subset in its capability string. `FF` in a capability list is a disabled-function sentinel, not a writable value.
- `00` = Unsupported on General/VP `2B`, `33`, `6A`, `A9`, `F5`, VP `8D`, `AA`, VP `E8`; treat as unavailable unless the model advertises a use.
- `04` (General/TD/VP; write-only on XG too) and VP `05`, `08` are factory resets; direct read blocked where overridden (General/TD/VP and VP `05`/`08`). Never write.
- `E2` has no fixed list: use `0` to the maximum returned by Get VCP `E2`.
- `72` gamma uses `gamma = 1 + value/100` (`0x78` = 2.2); VP `FE` = gamma of the current colour mode.
- Disruptive writes: `60` input, general `65` display mode, VP `AA` orientation, XG `E5`/`E6`/`ED` refresh/VRR, VP `E8` multi-picture (risk recorded as reversible), VP `F3` PIP source, TD `FA` touch disable.
- Custom `90`/`91` commands use the Realtek USB hub `0BDA:1100`; use over the video cable is not established. `90` set commands overwrite scaler calibration; never write. Only `91` gets are reads. Do not publish serials returned by `91:41`.
- `F6` wheel: poll bit7 after setting bits5-7 to start; clear bit7 to stop.
