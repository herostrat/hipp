# BenQ / ZOWIE

## Identification

- EDID manufacturer ID `BNQ` for BenQ (the XL-K layers also match `BNQ`); ZOWIE's own ID is not confirmed (`ZOW` is registered to Zowie Intertainment), so XL-K detection uses the EDID product code.
- Display name vs EDID product code: RD layers match the EDID monitor name `BenQ <model>`; XL-K layers match `BenQ XL…` / `ZOWIE XL…` names or `BNQ` plus an `XL…K` model name; XL-K product codes are `0x7F81`, `0x7F83`, `0x7F96`, `0x7F98` (model mapping not published).
- Three register sets share the vendor ID and conflict on `D9`, `E2`–`E8`, `F3`–`F8`, `FA`, `FD`: RD (RD240Q, RD270Q, RD280U/UA, RD280UG, RD320U/UA), XL-K (XL2411K, XL2436K, XL2540K, XL2540KE, XL2546K, XL2566K, XL2731K, XL2746K) and DNA calibration (SW/PD/PV). Select by model name.
- RD and XL-K use plain one-byte DDC/CI over the video cable. DNA uses DDC/CI frames to slave `0x37` over USB (FTDI FT232H MPSSE I2C or HID bridge `04A5:A005`); `FD`/`FE`/`FF` are then command pages, not plain VCP codes.

## Registers

Addresses are hex.

### RD series

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| 13 | Backlight control | rw | 0 Off, 1 On; OSD function only on RD280UG; 500 ms delay |
| 14 | Color temperature | rw | 4 5000K, 5 6500K, 8 9300K, 11 User define; only modes with ColorTempDefaultEnable |
| 19 | Low Blue Light level | rw | 0–5; only modes with LowBlueLightEnable; type normal (RD270Q, RD280UG) or plus (others) |
| 5F | Color gamut | rw | 0 sRGB, 1 AdobeRGB, 2 Native, 3 DCI-P3, 4 Rec.709, 5 Rec.2020; no RD profile enables it |
| 60 | Input | rw | 1 D-Sub, 3 DVI, 15 DisplayPort, 16 Mini DP, 17 HDMI/HDMI1, 18 HDMI2, 19 USB-C/USB-C1, 20 USB-C2, 21 Thunderbolt, 22 HDMI3; only inputs in the model profile |
| 62 | Volume | rw | 0–50 UI limit; device maximum kept separately |
| 67 / 71 / 86 / BE / EE / EF / F8 / FA | Power LED, FreeSync, Display mode, Quick input scan, RGB PC range, Resolution notice, Auto power off, Uniformity | rw | raw; no RD model profile enables these |
| 68 | USB-C charging flags | rw | `0x02` power-on, `0x04` standby, `0x08` power-off charging; RD270Q, RD280UG |
| 69 | USB-C configuration | rw | 0 USB 2.0, 1 USB 3.x; RD270Q 2560×1440 @144/@60 Hz; RD280UG 3840×2560 @120/@30 Hz |
| 6A | USB-C awake | rw | 0 Off, 1 On |
| 6F | Smart KVM | rw | 0 Off, 1 On; RD280UG |
| 72 | Gamma | rw | (γ−1)×100: 80 1.8, 100 2.0, 120 2.2, 140 2.4, 160 2.6; `0x3C` 1.6 and `0x77` sRGB exist but no RD profile enables; GammaEnable modes |
| 7D | PIP/PBP mode | rw | 0 Off, 1 PIP, 2 PBP, 5 PBP×4, 6 PBP 5:9, 7 PBP 3:1, 8 PBP 2:1; per model |
| 7E | Window source | rw | input code (as 60) of the window selected by A5; only while 7D ≠ 0; direct read blocked |
| 7F | Swap PIP/PBP windows | action | 1 Swap; only while 7D ≠ 0 |
| 80 | PIP size/position | rw | low byte 0 small, 1 medium, 2 large; high byte 0 upper right, 1 lower right, 2 upper left, 3 lower left; only 7D = 1 |
| 81 | B.I.+ / Visual Optimizer mode | rw | 0 Off, 1 B.I.+, 2 B.I.; UI name Visual Optimizer on RD270Q, RD280UG |
| 8D | Audio mute | rw | 1 muted |
| 94 | Audio mode | rw | 1 Standard, 2 Dialogue, 3 Music, 4 Cinema, 5 Game, 6 Studio, 7 User; RD270Q/RD280UG 1–3; RD280UG 700 ms delay |
| 99 | Equalizer gain | selector | subcodes 01 100 Hz, 03 300 Hz, 0A 1 kHz, 1E 30 kHz, 64 100 kHz; read: write (freq<<8)\|FF then read; set: (freq<<8)\|gain |
| A5 | Window select | rw | 0 None, 0x200 Window 2/PIP, 0x400 Window 3, 0x800 Window 4 |
| AA | Screen orientation | status | 1 Horizontal, 2 Vertical, 3 Reverse vertical; Auto Pivot off on RD280U/UA, absent on RD270Q |
| C9 | Firmware version | ro | raw |
| CA | OSD lock | rw | plain: 1 OSD locked, 3 ErP Lot5 lock, 4 CEL lock; bitfield: bits1–0 OSD (1 locked, 2 unlocked), (v & 0x14) == 4 ErP lock; LockStandardVersion 2.0 (RD270Q, RD280UG) = bitfield, else plain |
| CC | OSD language | rw | MCCS language codes |
| D0 / D1 | Night Protection level / Night hours | rw | D0 1–10; D1 0 Auto, 1 On, 2 Off |
| D6 | Power mode + flags | rw | low bits 1 On, 2 Standby, 3 Suspend, 4 Off; bits5–4 Deep Sleep (`0x20` on, `0x10` off); bits7–6 eco locking ((v & 0x3F)\|0x80 lock, \|0x40 unlock); disruptive |
| D7 / D9 | Rear light bar (MoonHalo) | rw | D7 high byte angle 1 270°, 2 360°; low bits7–4 state `0x10` Off, `0x20` On, `0x30` Auto; bits3–0 non-stop 0/1. D9 (color temperature 1–7 << 8) \| brightness 1–10; brightness not adjustable in Auto |
| DC | Picture mode | rw | see below; 500 ms delay |
| DF | VCP version | ro | raw |
| E2 / E3 | Brightness Intelligence / light meter | rw | E2 only modes with BIEnable; E3 RD270Q, RD280UG |
| E4 | KVM switch | rw | 1 Thunderbolt, 2 USB Type-B, 3 USB Type-C, 4 Auto; RD280UG 1000 ms delay |
| E5 | B.I. sensitivity | rw | 0–10 (RD270Q, RD280UG), 1–10 (RD240Q, RD280U/UA), 1–5 (RD320U/UA); 1/5 defaults when limits omitted |
| E6 | Daisy chain (MST) | rw | on/off; macOS daisy chain off everywhere |
| E7 / E8 / E9 | Eco/Privacy active time / mode / sensor distance | rw | E7 0 Off, 5/10/20/30/60 s, `0x50` 5 min, `0xA0` 10 min; E8 1 Display + MoonHalo, 2 Display (RD280UG); E9 1 Near, 2 Middle, 3 Far |
| F0 | AMA | rw | 0 Off, 1 High, 2 Premium; RD270Q, RD280UG |
| F3 | AI Contrast | rw | only modes with AiContrastEnable; RD270Q, RD280UG |
| F4 | DualView | rw | 0 Off; On = (second DC code << 8) \| 1; read high byte = mode; DualView Plus on RD280UG, RD320U/UA |
| F5 | PBP audio source | rw | 4 Main window, 5 Sub window; only while 7D is a PBP mode |
| F6 | Input auto switch | rw | 0 Off, 1 On; 1 also means picture blank on other BenQ series |
| FD | Color weakness filter | rw | (level 0–10 << 8) \| mode; mode 0 none, 3 red, 4 green; only modes with ColorWeaknessEnable |

Picture modes (`DC`): `0x0A` sRGB, `0x0F` M-book, `0x12` User, `0x1F` ePaper, `0x23` HDR, `0x28` Game, `0x30` Coding Dark, `0x31` Coding Light, `0x32` Cinema, `0x3A` Coding Paper. Each mode enables its own controls; HDR disables brightness/contrast except on RD240Q and RD270Q.

### ZOWIE XL-K

Plain one-byte DDC/CI; no HID or custom opcodes. Profile values are decimal.

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| 14 | Color temperature | rw | 4 5000K, 5 6500K, 8 9300K, 11 User |
| 19 | Low Blue Light | rw | continuous; profiles use 0 |
| 4D | Blur Reduction / DyAc | rw | 0 Off, 1 High, 2 Premium; backlight strobing; 200 ms wait (model profile 4000 ms); absent on XL2540K/KE |
| 4E / 4F | DyAc area (strobe phase) / intensity | rw | continuous; only while 4D == 1; absent on XL2566K |
| 60 | Input | rw | 1 VGA, 3 DVI, 15 DisplayPort, 17 HDMI1, 18 HDMI2; profile advertises `0x03 0x0F 0x11 0x12` |
| 72 | Gamma | rw | 80 1.8, 100 2.0, 120 2.2, 140 2.4, 160 2.6; 150 ms wait |
| 7A | Black eQualizer | rw | continuous; profiles 0–20 |
| 86 | Display mode (scaling) | rw | 1 1:1, 2 Full, 5 Aspect, 11 17in 4:3, 12 19in 4:3, 13 19in 5:4 (XL27), 14 19inW 16:10, 15 21.5in 16:9, 16 22inW 16:10, 17 23inW 16:9, 18 23.6inW 16:9 (XL27), 19 24inW 16:9 (XL27); 2000 ms wait (model profile 3000 ms) |
| 89 | Color Vibrance | rw | continuous; profiles 7–20 |
| B5 | Source Color Coding | ro | 0 RGB, 1 YUV |
| CD | LED indicator | rw | 0 Off, 1 Medium, 2 High |
| D2 | Serial number (indexed) | selector | select character 0x00–0x0C, then read; `0x??10`–`0x??1C` replaces a character; never write |
| D5 | Instant Mode | rw | 0 Off, 1 On; 100 ms wait (model profile 350 ms) |
| D9 | Save Gamer setting | action | 24 Gamer1, 25 Gamer2, 26 Gamer3; stores current settings (overwrites slot); never write |
| DC | Picture mode | rw | 0 Standard, 3 Movie, 11 Photo, 12 sRGB, 14 ECO, 21 FPS1, 22 FPS2, 23 RTS, 24 Gamer1, 25 Gamer2, 26 Gamer3; advertised `0x00 0x03 0x15–0x1A`; 1000 ms wait (model profile 3000 ms) |
| E0–E5 | Gain offsets R/G/B, DyAc+ off (E0–E2) / on (E3–E5) | rw | difference from mode default; sign encoding unknown; never write |
| E6 | FreeSync | rw | on/off; absent on XL2566K |
| E7 | Fast Response (DDC/CI) | unknown | 1 On; written around the capabilities request; never write |
| E8 | XSS command version | ro | version; `0x0100` = new model (F3 > 4 allowed); XL2566K, XL2731K, XL2746K |
| EA | Dynamic Contrast | rw | 0 Off, 1–5 level |
| ED | S Switch status / sync | unknown | read 0 not connected, 1 K-series S Switch connected; write 24/25/26 sync Gamer1–3 (overwrites slot); XL2566K; never write |
| EE | RGB range | rw | 0 RGB 0–255, 1 RGB 16–235, 2 Auto |
| EF | Resolution notice | rw | 0 Off, 1 On; absent on XL2566K |
| F0 | AMA | rw | 0 Off, 1 High, 2 Premium |
| F3 | Colour table copy | unknown | 0 Standard, 1 FPS1, 2 FPS2, 3 RTS, 4 Movie; copies a preset's colour background into the current mode; > 4 only when E8 = `0x0100`; restore not established; never write |
| F4 | Senseye demo | rw | 0 Off, 1 On; absent on XL2566K |
| F5 | Brightness for DyAc off | rw | continuous |
| F6 | Picture blanking | rw | 0 Off, 1 Blank; blanks the picture |
| F7 | Input auto switch | rw | 0 Off, 2 DP + HDMI |
| F8 | Auto power off | rw | 0 Off, 10/20/30 min |
| F9 | Brightness for DyAc Premium/High | rw | high byte Premium, low byte High (`0x644B` = 100/75) |
| FA | Buzzer | rw | 0 Off, 1 On |
| FB | Smart Scaling | rw | continuous |
| FD / FE / FF | Color weakness / red level / green level | rw | FD 0 Off, 1 Red filter, 2 Green filter; FE only while FD == 1; FF only while FD == 2; absent on XL2566K |

### Calibration DNA pages

Documentation-only reference for the calibration protocol; no DNA layer is present in the DDC/CI catalog.

Command pages are accessed as DDC/CI payloads: get `01 <page> <cmd> <sub>`, set `03 <page> <cmd> <sub> <data>`; reply data starts at byte 7.

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| FD | PMU flag page | selector | `02 00` flag status (get/set); `02 01` flag name (get/set) |
| FE | DNA settings page | selector | multiplexer for the subcommands below |
| FE 01 | Colour temperature | selector | 00 preset, 01 RGB gain, 02 RGB gain EEPROM (destructive), 03 max |
| FE 02 / 0E / 0F / 10 / 1B | Gamma / preset mode / native mode / display channel / gamut | selector | get and set forms |
| FE 07 | Calibration mode | selector | 00 index, 01 PWM, 02 RGB gain, 04 post-gamma LUT, 05 3×3 matrix, 06 save to EEPROM (destructive), 07 pre-gamma LUT, 09 3D LUT data, 0A uniformity table, 11 3D LUT info, 14 pre-gain, 15 SDR/HDR path |
| FE 09 | 6-axis | selector | 04/05 hue and maximum, 06/07 saturation and maximum |
| FE 0A / 0D / 11 / 13 / 18 / 19 / 1A | Input / uniformity / OSD / bypass / HDR / pattern / backlight | selector | 0A input list and index; 0D uniformity on/off; 11 OSD control; 13 00–03 bypass pre-gamma/post-gamma/3D LUT/matrix, 04–07 load linear tables; 18 HDR auto switch; 19 internal pattern on/RGB/size/position; 1A backlight for auto-calibration |
| FF | DNA info page | selector | reads: 01 name, 02 serial, 03 production date, 04 firmware, 05 scaler ID, 06 maintenance date, 07 backlight steps, 09 LUT/gamma info, 0A gamut, 0B colour temperatures, 0C preset modes, 0E native resolution, 0F calibration slots/names, 10 uniformity info, 13 calibration type, 15 settings, 17 embedded calibrator, 18 MCU status |
| FF 06 / 0F / 17 | Info page setters | selector | overwrite maintenance date, calibration slot names, embedded calibrator (motor, correction matrix, auto-calibration); never write |
| D2 | Asset tag (DNA page only) | `rw, never write` | `01 D2` read, `03 D2 <ascii>` write; destructive; collides with XL-K `D2` serial selector |
| C0 | Usage time | ro | `01 C0` |

## Model selection

- RD layers match display names only: RD240Q, RD270Q, RD280U/RD280UA, RD280UG, RD320U/RD320UA. No product code is used.
- XL-K layers match `BenQ`/`ZOWIE` names or `BNQ` + model pattern; the four XL product codes are not mapped to models.
- DNA documentation applies to the calibration model list: SW series (SW321C, SW271C, SW270C, SW272U, SW272Q, SW242Q, SW272QN; SW240 EOL), PD series and PV series. The scaler is identified from `FF 05` (MST = MStar, RTD = Realtek).

| Feature | RD240Q | RD270Q | RD280U/UA | RD280UG | RD320U/UA |
|---|---|---|---|---|---|
| Inputs (60) | DP, HDMI, USB-C | DP, HDMI, USB-C | DP, HDMI, USB-C | DP, HDMI, USB-C | DP, HDMI1, HDMI2, USB-C |
| Picture modes (DC) | 7 | 10 | 8 | 10 | 9 |
| PIP/PBP (7D–80, A5, F5) | off | – | off | PIP, PBP, 3:1, 2:1 | PIP, PBP, 3:1 |
| DualView (F4) | off | – | off | Plus | Plus |
| KVM (E4), Smart KVM (6F) | – | – | – | Type-B/C/Auto; Smart KVM | – |
| MoonHalo (D7, D9) | – | – | on | on | on |
| Backlight (13) | – | – | – | on | – |
| Eco/Privacy (E7–E9) | 5–60 s | – | 5–60 s | 5 s–10 min, MoonHalo | 5–60 s |
| Daisy chain (E6) | on | – | on | on | on |
| Auto Pivot (AA) | on | – | off | on | on |
| Audio modes (94) | – | 1–3 | – | 1–3 | – |
| AI Contrast (F3) | – | on | – | on | – |
| B.I. naming (81) | B.I.+ | Visual Optimizer | B.I.+ | Visual Optimizer | B.I.+ |
| Low Blue Light (19) | Plus | normal | Plus | normal | Plus |
| Lock layout (CA) | plain | bitfield, ErP, eco lock | plain | bitfield, ErP, eco lock | plain |
| OSD functions (CC, F6, 68, 69, 6A, D6 deep sleep, F0) | – | on | – | on | – |

XL-K per-model differences: XL2540K/KE have no `4D`; XL2411K, XL2436K and XL2546K lack `E8`/`ED`; XL2731K/XL2746K lack `ED`; XL2566K lacks `4E`, `4F`, `5A`–`5E`, `6C`, `6E`, `70`, `8A`, `90`, `9B`–`A0`, `E6`, `EF`, `F4`, `FD`–`FF`.

## Quirks and safety

- `CA` has two layouts (plain or bitfield, chosen by the model profile); `D6` carries power mode plus Deep Sleep and eco-lock bits and can change the power state.
- `7E` cannot be read directly; `99` needs a selector write `(freq<<8)|FF` before reading. `4E`/`4F` are valid only at `4D == 1`; `FE`/`FF` only per `FD`.
- Never write `D2` (serial/asset tag), `D9`/`ED` (Gamer slots), `E0`–`E5` (sign unknown), `E7`, or `F3` (restore not established).
- `F6 = 1` blanks the picture; restore 0. `E7` is written around the capabilities request on XL-K.
- Standard resets `04` and `08` are destructive; RD280UG needs 2000 ms after `04` and all models 5000 ms after `08`.
- Write delays: RD `DC` 500 ms, `94` 700 ms, `E4` 1000 ms, `13` 500 ms; XL-K `86` 2000 ms, `DC` 1000 ms, `72` 150 ms, `7A`/`D5`/`F6` 100 ms, `4D`–`4F` 200 ms.
- DNA `FD`/`FE`/`FF` are multiplexers: never send a plain one-byte read. LUT, matrix, EEPROM, embedded-calibrator and asset-tag writes overwrite stored calibration or factory data.
