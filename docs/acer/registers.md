# Acer

## Identification

- EDID manufacturer ID `ACR` (Acer, Predator, ConceptD, projectors).
- Acer monitors share one fixed register layout. Monitor functions come from the capabilities selector lists (`E0(...)`, `E7(...)`) and monitor query registers `E3` (supported picture modes) and `E4` (model category); projectors use `EE` as projector ID. No per-model register table exists.
- ConceptD family: EDID model name matches `^(?:Acer\s+)?(?:CP|CM)`.
- Projector set: EDID model name is `V6520`, `G550`, `H6531BD`, `P1655`, `X1627H`, `WVGA PJ`, `SVGA PJ`, `XGA PJ`, `720P PJ`, `WXGA PJ`, `1080P PJ`, `WUXGA PJ` or `4K PJ`, **and** `EE` reads `0x0ACE`. Otherwise the monitor set applies.
- `E4 = 3` selects Predator UI branding only; 1, 2, other values and a failed read show the Acer UI.

## Registers

### Monitor set

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `87` | Saturation (setter) | unknown | Writes saturation to MCCS Sharpness `87`; the getter reads `8A`. Direct read blocked; never write. |
| `E0` | Selector page (data `E1`) | selector | Selectors below. A read writes the selector first; never write. |
| `E1` | Data for `E0` | unknown | Meaningful only after an `E0` selector write; direct read blocked. |
| `E2` | Display Mode | rw | 0 User, 1 Standard, 2 ECO, 3 Graphic, 4 Movie, 5 Action (Game 1), 6 Racing (Game 2), 7 Sports (Game 3), 8 AdobeRGB, 9 sRGB, 10 Rec.709, 11 HDR, 12 Reading, 13 Darkroom, 14 DCI-P3, 15 CAD/CAM; 16-18 save Game 1-3 (16/17 = Calibration 1/2 on ConceptD); 32/33 Calibration 1/2. Never write. |
| `E3` | Supported Display Modes | ro | Flags: 1 Darkroom, 2 Reading, 4 HDR, 8 Rec.709, 16 sRGB, 32 AdobeRGB, 64 Game 3, 128 Game 2, 256 Game 1, 4096 DCI-P3 (ConceptD). Bits 9-11 are never indexed. |
| `E4` | Model Category | ro | 1/2 Acer, 3 Predator; selects UI branding only. |
| `E5` | Black Boost | rw | Slider 0-10, reset 5; read only when `E5` is advertised. |
| `E7` | Selector page (data `E8`) | selector | Selectors below. A read writes the selector first; never write. |
| `E8` | Data for `E7` | unknown | Meaningful only after an `E7` selector write; direct read blocked. |
| `E9` | Calibration Mode / colour-space selector | unknown | Some firmware writes `E9` then `EA`, others access `E9` directly; the old getter writes `E9` = last `E2` value. Destructive; never write. |
| `EA` | Color Space (calibration) | unknown | 0 AdobeRGB, 1 sRGB, 2 REC709, 3 EBU, 4 P3-D65, 5 SMPTE-C, 6 P3-DCI. Never write. |
| `EB` | Selector page (data `EC`) | selector | 0 FreeSync, 1 VRB, 2 Ultra Low Latency, 3 Advanced Black Boost, 4 Aim Point Color, 5 Sniper Ratio, 6 Sniper Size, 7 Sniper Night Vision. Values unknown; no caps gate; never write. |
| `EC` | Data for `EB` | unknown | Meaningful only after an `EB` selector write; direct read blocked. |
| `D6` | Power Mode | rw | 1 on, 4 power saving, 5 off; the UI toggle writes 1/5. Disruptive. |
| `04` | Factory Reset | wo | 1 reset; never write. |

### `E0` selectors (data `E1`)

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `E0:00` | Key Lock | selector | 0 off, 1 on; locks the OSD buttons. |
| `E0:01` | Power Key Lock | selector | 0 off, 1 on. |
| `E0:02` | Power Indicator | selector | 0 off, 1 on; power LED. |
| `E0:03` | Serial Number | selector | Read only. 22 ASCII characters: write `E1` = block 0-5, wait 50 ms, read `E1`; each word holds 2 characters. The block write is needed even to read. Private data; never read or write. |
| `E0:04` | Over Drive | selector | 0 off, 1 Normal, 2 Extreme. |
| `E0:05` | Refresh Rate Num | selector | 0 off, 1 on; OSD frame-rate counter. |
| `E0:06` | Aim Type | selector | Raw; OSD crosshair; the setter passes the value unchecked. |
| `E0:07` | ColorSense | selector | 0 Off, 1 On. |
| `E0:08` | Lighting Selection | selector | 0 Off, 1 On, 2 PC. |
| `E0:09` | LightSense | selector | 0 Off, 1 On. |
| `E0:0A` | ProxiSense | selector | 0 Off, 1-3 Level 1-3. |
| `E0:0B` | Firmware Version | selector | Read only; format unknown. |

### `E7` selectors (data `E8`)

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `E7:00` | Blue Light | selector | 0 off, 1 80 %, 2 70 %, 3 60 %, 4 50 %; also sets brightness/contrast to 80/50, 75/50, 65/50, 60/50. |
| `E7:01` | Gamma | selector | 0 1.8, 1 2.0, 2 2.2, 3 2.4, 4 2.6; the UI offers 1.8/2.2/2.4/2.6. |
| `E7:02` | Color Temperature | selector | 0 Warm, 1 Normal, 2 Cool, 3 Blue Light, 4 User (enables R/G/B gain). |
| `E7:03` | USB Port Select | selector | 0 Auto, 1 USB-B, 2 USB-C; moves the USB upstream port. |

### Projector set (`E0`-`EF` direct)

All projector registers except `EE` have direct reads blocked and are never write; `EE` is read-only.

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `E0` | Display Mode | `rw, never write` | 0 Standard, 1 REC709, 2 Movie, 3 Game Dark, 4 Game Bright, 5 Football, 6-8 User1-3, 9 Dark Cinema, 10 Game, 11 Sports, 12 Silent, 13 User, 14 Bright, 15 Presentation, 16 sRGB, 17 EcoPro, 18 Game Auto, 19 Dark FPS, 20 Bright FPS. |
| `E1` | LumiSense | `rw, never write` | 0 Off, 1 Normal, 2 Boost, 3 DB. |
| `E2` | Bluelight Shield | `rw, never write` | 0 Off, 1 Low, 2 Medium, 3 High. |
| `E3` | Color Profile | `rw, never write` | Values not named. |
| `E4` | Gamma | `rw, never write` | 0 1.3, 1 1.8, 2 2.0, 3 2.2, 4 2.2 S-curve, 5 2.2 BE1, 6 2.2 BE2, 7 2.2 WE, 8 2.2 CE, 9 2.4. |
| `E5` | ECO | `rw, never write` | 0 Off, 1 On, 2 Pro (Pro only when `EF` reports EcoPro). |
| `E6` | 3D Function | `rw, never write` | 0 Off, 1 DLP-Link, 2 VESA, 3 DLP 3D 120. |
| `E7` | 3D Format | `rw, never write` | 0 Auto, 1 Frame Packing, 2 SBS Half, 3 SBS Full, 4 Top-Bottom, 5 Frame Sequential, 6 Field Sequential. |
| `E8` | 3D Invert | `action, never write` | Write 1 to invert. |
| `E9` | Source Input | `rw, never write` | Values not named. |
| `EA` | Supported Display Modes | `ro, blocked` | |
| `EB` | Supported Gamma | `ro, blocked` | |
| `EC` | Supported 3D Functions | `ro, blocked` | |
| `ED` | Supported Input Sources | `ro, blocked` | |
| `EE` | Projector ID | `ro, blocked` | `0x0ACE` = Acer projector. |
| `EF` | EcoPro Support | `ro, blocked` | |
| `59`-`5E` | 6-axis Saturation R/Y/G/C/B/M | `rw, never write` | 59 R, 5A Y, 5B G, 5C C, 5D B, 5E M. |
| `9B`-`A0` | 6-axis Hue R/Y/G/C/B/M | `rw, never write` | MCCS 6-axis hue codes. |

## Model selection

- `acer-conceptd` family: `^(?:Acer\s+)?(?:CP|CM)`. `CP3271K P` uses fixed `E3` mask `0x1E14`; `CM2241W` uses `0x1E30`. The masks clear the Game 1-3 bits, so `E2 = 16/17` means Calibration 1/2 on these models.
- ConceptD button remaps: `CM2241W` ECO sends 15 and Rec.709 sends 14; ConceptD (`CP*`/`CM*`, excluding CM2241W) Movie sends 15, second sRGB sends 14, Rec.709 sends 11; `CP3271K P` AdobeRGB sends 9. `E2 = 16/17` is also a Game-save action on models that report Game bits in `E3`. Check the E3 bitmask before interpreting E2 values.
- `acer-conceptd-calibration`: applies to `CP3271K P` and `CM2241W`; `E2` adds 16 Calibration 1 and 17 Calibration 2.
- Projector family: the projector name list above, confirmed by `EE = 0x0ACE`.
- `g246hl-fw-2.1` firmware layer (product code 767, firmware 2.1): `14` uses relative presets because MH is zero; `60` input is VGA 1, DVI 1 = 3, HDMI 1 = 17; `C6` is read only.

### G246HL firmware 2.1

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `14` | Color Preset | `rw` | Relative presets only (reported MH is zero); never write |
| `60` | Input Source | `rw` | `01` VGA, `03` DVI 1, `11` HDMI 1; never write |
| `C6` | Application Enable Key | `ro` | Read only; never write |

## Quirks and safety

- Selector reads are writes: read = write selector to `E0`/`E7`/`EB`, wait 50 ms, read `E1`/`E8`/`EC`. Never read a selector unless the selector byte is advertised in caps (`E0(...)`, `E7(...)`); `EB` has no caps gate.
- `E1`, `E8` and `EC` are meaningful only after the matching selector write; direct reads are blocked. The layer advertises reads only for `E0`-`EF`.
- The monitor and projector sets reuse `E0`-`EF` with different meanings; identify the set first.
- `87` is MCCS Sharpness but the Acer saturation setter writes it; the getter reads `8A`.
- `E2` 16/17/18 are save actions (mode + 11) sent only from Game modes; on ConceptD 16/17 are calibration presets. Ambiguous values: 0x0E, 0x0F, 0x10, 0x11, 0x12, 0x14, 0x20, 0x21.
- `04 = 1` restores factory defaults; never write. `D6` power control and `E7:03` USB port selection are disruptive. `E9`/`EA` calibration writes are destructive.
- `E0:03` serial number is private; the block write is needed even to read. Never read or write it in a public tool.
- `E5` is read only when `E5` is advertised in caps.
- `E3` bits 9-11 are never indexed; their meaning is unknown.
