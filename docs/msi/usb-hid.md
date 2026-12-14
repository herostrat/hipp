# MSI Monitor USB HID Protocol

Scaler control uses USB HID report `0x01` with ASCII frames. Video on DisplayPort/HDMI does not carry this protocol; a USB upstream connection (USB-B, or USB-C upstream/hub on KVM models) is required. Select the register map only from the identification reads below.

## USB Identification

| Item | Value |
|---|---|
| VID:PID | `1462:3FA4` |
| Product string | `MSI Gaming Controller`, or `MSI Monitor <model>` on newer models |
| Interface | HID, interface 0; interrupt OUT `0x01`, IN `0x02`, 64-byte packets |
| Scaler report ID | `0x01`; payload is ASCII, `\r`-terminated |
| USB serial | Fixed firmware constant, identical across units of a model/firmware family; not unique, not a unit identifier |
| LED reports | Feature reports `0x71` (78 bytes, 2×9 LEDs) and `0x72` (168 bytes, 2×24 LEDs) via HID control transfers |

Alternate IDs may enumerate on some models: `1462:3FA3` (alternate HID device, scaler framing not established), `0416:5020` (likely USB controller bridge) and `1038:1126` (likely separate LED controller). Which models use them is unknown; do not assume scaler framing on these. `1462:3FA4` report `0x01` is the scaler endpoint. Only one host application can hold the interface at a time, and a Type-C KVM selection moves the hub and this HID device to the selected host, so disconnect/reconnect during KVM switching is expected.

## Frame Syntax

The first byte of each HID report is the report ID `0x01`; the remaining bytes are ASCII.

| Operation | Request payload | Reply payload |
|---|---|---|
| Get | `58` + code(5) + `\r` | `5b` + code(5) + value + `\r` |
| Set | `5b` + code(5) + value + `\r` | `5600+` + `\r` = accepted |
| Set, unsupported code | — | `56006` |
| Set, rejected | — | `5600-` |

Examples: brightness get `5800400\r`, reply `5b00400` + `048` + `\r`; set `5b00400048\r`.

Code encoding: each of the five code characters is `chr(0x30 + n)`. For `n ≤ 15` this matches hexadecimal digits, with `:` `;` `<` `=` `>` `?` standing for A–F. Values `n > 15` continue through ASCII (`@` = 16, `A` = 17, `B` = 18, `D` = 20, `E` = 21), so `008;0` (0x8B0) and `008B0` are different codes and `002A0` is valid although a hex-only scan misses it. Some payload frames use a four-character code prefix (for example `001e`, `001f`, `001g`, `001h`, `001n`, `001q`, `002<`, `002>`, `002?`, `006<`); the remainder is built payload, not a plain numeric value.

| Value encoding | Rule | Typical use |
|---|---|---|
| Single offset | 1 char, `chr(0x30 + value)`; values above 9 occupy `:` onwards | Small enums, black tuner, language, volume |
| Decimal | Zero-padded ASCII digits, usually 3 chars (`048`, `100`) | Brightness, contrast, RGB channels, timeout |
| Base-100 offset | Last char carries 0–99, earlier chars use base 208 | Multi-char offset fields, including model-index field |
| Triple offset | Three offset chars, one per channel | RGB, saturation, hue |
| Base-60 pair | Two offset chars per timer (minutes, seconds) | Alarm/timer times |
| String | ASCII text; panel model prefixed with byte `0x12` | Identification strings |

The numeric range alone does not determine the encoding; some newer registers use decimal where older equivalents use offset form. Reply quirks: alarm-clock replies may not echo the code, and some models pad positions 5–7 with `00` bytes (one model always replies `5b00000` to game-mode get), so parse the reply prefix first and tolerate these forms. Pacing: ≥25 ms between gets, 200–250 ms after sets, 1000 ms after the panel-resolution-type get.

## Identification and Model Selection

Read `00140` and `00150` before any other register. Do not scan the code space to identify a display.

| Code | Name | Format |
|---|---|---|
| `00140` | Model index | 3-char value field `00` + byte `0x30 + index` (single byte, may be non-printable) |
| `00150` | Board/UART version | ASCII `Vnn`; changes with board or firmware revision of the same model |
| `001;0` / `001<0` | Panel resolution type / firmware version | Numeric or offset value |
| `001?0` | Panel model | Byte `0x12` + ASCII model string |
| `00170` | Current refresh rate | Decimal Hz (`060`, `144`, `240`) |
| `00130` / `00131` | Serial / serial + checksum | 13 ASCII chars (plus sum of ASCII bytes mod 256); private, never log or publish |
| `00120` | Current combined mode | Index into the model's game-mode + professional-mode list; read-only |

Selection rule: the (`00140` index, `00150` version) pair selects the register/value table. The same index pairs with several `Vnn` values across firmware revisions, and mode/feature lists can grow on newer firmware; gaps in the index space are unused. An unknown index means use only the universal subset (brightness, contrast, sharpness, colour temperature, input, game/professional mode) and treat `56006` as the feature boundary. The same wire code can differ by family (for example `004:0` is Gamma on some models, Display HDR on others; `00850` meaning varies), so per-model tables are mandatory.

| Index | Model | Index | Model | Index | Model | Index | Model |
|---:|---|---:|---|---:|---|---:|---|
| 1 | MPG27CQ | 53 | MAG274QRF-QD | 100 | MAG323UPF | 111 | MPG 321URX QD-OLED |
| 6 | MAG271CQR | 75 | MAG321QR | 106 | MAG274QRF-QD E2 | 122 | MD272UPH |
| 10 | MAG321CQR | 76 | MAG274QRX | 107 | MPG 491CQP QD-OLED | 132 | MPG 274URDFW E16M |
| 11 | MAG321CURV | 85 | MD272QP | 110 | MPG 271QRX QD-OLED | 14 | MPG341CQR |
| 18 | MAG251RX | 96 | MEG 342C QD-OLED | 43 | MPG273CQR | 42 | MAG274R |

Indexes 135, 137, 142, 144, 145, 147, 149 and 153 are the long-command models named in the Long Command section.

## Register Map

Value lists are per model unless stated as universal. `R` = get supported, `W` = set supported.

**System and status**

| Code | Function | Values / notes | Access |
|---|---|---|---|
| `00100` | Power | Write `0` = off | W |
| `00110` | Macro key / quick charge | Get: `0` idle, `1` pressed; set on some models: quick charge on/off | R/W |
| `00140`–`001?0` | Identification | See Identification table | R |
| `00160` / `00180` / `00190` | FreeSync status / quick-charge status / HDR status | Model-dependent; quick-charge get code differs from set code `00110` on some models | R |

**Gaming**

| Code | Function | Values / notes | Access |
|---|---|---|---|
| `00200` | Game mode | `0` User, `1` FPS, `2` Racing, `3` RTS, `4` RPG, `5` Premium Color (where present) | R/W |
| `00210` | Black tuner | 0–20, offset encoding | R/W |
| `00220` | Response time | `0` Normal, `1` Fast, `2` Fastest | R/W |
| `00230` | Motion blur reduction / image anti-blur | `0` on, `1` off; disables zero-latency and HDCR controls while on | R/W |
| `00240`, `00250`/`00251` | HDCR; refresh counter + position | Off/on; position LT, RT, LB, RB (+custom) | R/W |
| `00260`–`00263`, `001f` | Alarm clock; alarm ×4 payload | Mode off or 1–4; index 1–4; time 0–5999 s base-60; position LT/RT/LB/RB (+custom); `001f` carries four times + count 1–4. Reply may not echo code | R/W |
| `00270` / `00271` | Crosshair / screen assistance; colour | Off plus per-model icon list; colour white/red/auto where present | R/W |
| `00280` / `00290` | Adaptive-Sync / FreeSync; zero latency | Off/on — see Safety for `00280` | R/W |
| `002:0` | Screen size / aspect | Per model: auto, 4:3, 16:9, 21:9, 1:1, 19in/24in sizes, 32:9 on ultrawide — see Safety | R/W |
| `002;0` | Night vision | Off, normal, strong, strongest, AI | R/W |
| `002A0`–`002A2` | OptixScope | On/off, size, ratio | R/W |
| `002B0` / `002D0` / `002E0` | AI Vision / DSC / AI dual mode | Off/on per model | R/W |
| `002<` `002>` `002?` / `002=0` | Custom positions | Payload frames for screen-assistance, alarm and refresh-counter positions; position reset | W |

**Picture and colour**

| Code | Function | Values / notes | Access |
|---|---|---|---|
| `00300` | Professional mode | Per-model list; see mode note below | R/W |
| `00310` | Eye saver / low blue light | Off/on | R/W |
| `00340` | Image enhancement | Off, weak, medium, strong, strongest | R/W |
| `00400` / `00410` | Brightness / contrast | 0–100 decimal | R/W |
| `00420` | Sharpness | 0–5 | R/W |
| `00430` | Colour temperature | Cool, normal, warm, custom; Kelvin list 5000K–10000K + custom on wide-gamut models | R/W |
| `00431`–`00434` | Red, green, blue, RGB triple | Channels 0–100 individually, or three offset chars in `00434` | R/W |
| `00435` / `00440` | Aspect ratio | Get code `00435`, set code `00440` | R/W |
| `00460` / `00480` | Gray level; low blue light | 0–20; off/on (some models; `00480` duplicates `00310` function) | R/W |
| `00490` / `00491` | Local dimming / custom | Off/on; custom level decimal | R/W |
| `004:0` | Display HDR or Gamma | Meaning depends on model family | R/W |
| `004=0`, `004=1` | Zoom on/off, zoom location | PS341WU picture controls | R/W |
| `004;0`–`004;2`, `004<0`–`004<2` | Saturation / hue, RGB/CMY/overall | Triple offset values | R/W |
| `004?0`, `004@0`, `004A0`, `00740` | Brightness uniformity; Gamma; halo dimming; RGB LED brightness | Off/on; 1.8/2.0/2.2/2.4/2.6 where exposed here; decimal levels | R/W |

Mode note: `00120` indexes the combined list. Game modes occupy `00200` values 0–5. Professional modes occupy `00300` per model (common sequences: user/reader/cinema/designer/HDR; user/anti-blue/movie/office/sRGB/Adobe RGB/DCI-P3/eco; user/Adobe RGB/DCI-P3/sRGB/HDR/cinema/reader/BW/DICOM/eyecare/calibration). Newer firmware can add sRGB/Adobe RGB/DCI-P3 slots to the same model.

**Input, PIP/PBP and KVM**

| Code | Function | Values / notes | Access |
|---|---|---|---|
| `00500` | Input | HDMI1, HDMI2, DP, USB-C (order and count per model) | R/W |
| `00510` | Auto scan | Off/on | R/W |
| `00600` | PIP/PBP mode | Off, PIP, PBP; extended PBP×2/×3/×4 on some models | R/W |
| `00610` / `00620`, `00611` / `00612` | PIP/PBP inputs | Input list; assignment of the two codes swaps on some families | R/W |
| `00630` / `00640`, `006<` | PIP size / position; PIP custom position | Small/medium/large; LT, RT, LB, RB; payload frame for custom position | R/W |
| `00650` / `00660` | Display switch / sound toggle | Action, write `1`; on four-input models these get P1/P2 input instead | W/R |
| `00670` / `00680` / `006;0` | P3 / P4 / PBP sound input | Four-input models | R/W |
| `006=0` / `006>0` | PBP mode / PBP customise | Newer models | R/W |
| `008>0`, `008>1`–`008>4` | KVM upstream; KVM per input | `0` auto, `1` upstream (USB-B), `2` Type-C — see Safety; per-input HDMI1/HDMI2/DP/Type-C, Type-C get code `00841` on some models | R/W |

**OSD, audio and power**

| Code | Function | Values / notes | Access |
|---|---|---|---|
| `00800` | OSD language | Offset char: `0` Chinese, `1` English, `2` French, `3` German, increasing per model — see Safety | R/W |
| `00810` / `00820` / `00830` | OSD transparency / timeout / screen information | 0–5; 0–30 s; off/on | R/W |
| `00840` | Factory reset | Fixed frame `5b00840001\r` — see Safety | W |
| `00850` / `00860` | Audio enable or input; RGB LED enable | Meaning and list per model; LED off/on | R/W |
| `00870` | Volume | 0–100, offset char (`'0' + value`) | R/W |
| `00880` | Power button / deep sleep | Off, standby | R/W |
| `00890` / `008?0` | ECO friendly / ECO mode | Off/on per model | R/W |
| `008:0` | HDMI CEC | Off/on | R/W |
| `008;0` | DP overclocking | Off/on per model | R/W |
| `008@0` / `008A0` | HDMI 2.1 / USB-C PD charge | Off/on per model | R/W |
| `008B0` / `008=0` | Power LED; sound tune | Off/on | R/W |
| `008<1` / `008<2` / `008<3` | Auto brightness / ambient RGB / custom brightness | Off/auto/custom; off/on; decimal 0–100 | R/W |

**Navigation keys and RGB LED**

| Code | Function | Values / notes | Access |
|---|---|---|---|
| `00900`–`00930` | Navi key up/down/left/right | Per-model function index; common list: off, brightness, game mode, crosshair, alarm, input, PIP/PBP, refresh rate, info, night vision, OptixScope, KVM | R/W |
| `0x71` / `0x72` | RGB LED groups | Feature reports 78 bytes (2×9) / 168 bytes (2×24); effects 0 off, 1 static, 2 breathing, 3 blinking, 5 flashing, 6 blinds, 8 meteor, 0x1A rainbow, 0x1F random | R/W |

**OLED care**

| Code | Function | Values / notes | Access |
|---|---|---|---|
| `00;00` | Pixel shift | `0` slow, `1` normal, `2` fast | R/W |
| `00;10` | Panel Protect | Fixed frame `5b00;10001\r` starts the panel refresh — see Safety | W |
| `00;20`–`00;23` | Static screen detection | Off/on; start-in, time-required and reducing-level sub-options | R/W |
| `00;50` / `00;51`, `00;60` / `00;61` | Multi-logo detection / level; taskbar detection / level | Off/on; reducing level | R/W |
| `00;70` / `00;71`, `00;80` / `00;81` | Boundary detection / level; V-split detection / level | Off/on; reducing level | R/W |
| `00;90` | Protect notice | `0` auto, `1` every 24 h of use | R/W |
| `00;11`, `00;30`, `00;40`–`00;42` | Unassigned/reserved | Do not access; `00;4x` may reach the panel-refresh path | — |

## Long Command (256-Byte)

Models with index 135 (MPG 271QR QD-OLED X50), 137 (MPG 341CQR QD-OLED X36), 142 (MPG 322UR QD-OLED X24), 144 (MAG 271KPD7), 145 (MEG X), 147 (MAG 322URD16), 149 (MPG OLED 322URDY24) and 153 (MAG 401QR20) accept one whole-state frame instead of per-register sets.

- Set: 256-byte buffer, prefix `5b001q` in bytes 0–5. Each later byte is one setting as `chr(0x30 + value)`; unused bytes are `0xFF`. Read current state first and preserve unchanged slots, otherwise defaults overwrite them.
- Get: `5800<00\r` (all functions) and `5800<10\r` (all behaviour) read state back. The reply layout is model-family-specific and undecoded; the offset table below describes only the **set** buffer. Do not write back a buffer whose layout has not been validated for that model.
- This frame also carries functions with no short code: six-axis colour, AI crosshair/sensor features, HDR/SDR brightness, sound EQ, AI scaling/gauge overlays.

Common slot map (byte offsets, identical on most long-command models; a missing slot means the model lacks the function):

| Bytes | Slots |
|---|---|
| 6–12 | AI crosshair switch, crosshair, AI colour, icon size |
| 13–31 | Screen-assistance X/Y, AI Vision, AI care sensor block (22–31 where present) |
| 32–39 | KVM upstream, KVM Type-C, anti-blur, OptixScope, OptixScope ratio, Display HDR, DSC, HDMI 2.1 |
| 40–66 | Adaptive-Sync, timer mode, timer min/sec ×4 (42–49), timer index/position, alarm X/Y, refresh counter + position, refresh-rate X/Y |
| 70–88 | Screen size, brightness, contrast, sharpness, enhancement, colour temperature, RGB (77–79), eye care, saturation, six-axis colour (82–87), gamma |
| 89–112 | Input, PD charge, auto scan, PIP switch/source/size/ratio/location/X/Y, display/audio switch, PBP switch/mode/adjust/source |
| 131–160 | Power LED, RGB LED, RGB brightness, OSD X/Y, OSD rotate, transparency, timeout, ultra-low-power, HDMI CEC, hotkeys (147–150), screen info, AI crosshair colour triplets (152, 155, 158) |
| 174–248 | SDR brightness, volume, mute, HDR brightness, corner uniformity, flicker reduction, AI dual mode, SLMB sync, response time, HDCR, AI scene/scaling/gauge block (199–234), sound EQ (235–239), screen-size Y, ultra-low-latency, ultra-deep-black, brightness uniformity, HDMI console mode |

Coordinates (screen assistance, alarm, refresh counter, PIP, OSD, AI gauge) occupy multi-byte fields at the X/Y offsets and are encoded as decimal digit groups, not a single offset char. Colour triplets occupy three consecutive bytes per channel group.

## DDC/CI Coexistence

HID is the control channel for extended OSD functions; DDC/CI runs in parallel over the display cable and exposes only standard MCCS codes. No vendor-specific VCP code with a known function exists on these models. Capabilities strings on Novatek-scaler models report `model(FALCON)`; some models return malformed capability strings that strict parsers reject. Known quirks: on some OLED models VCP `14` (colour preset) read and write numbering differ, so writes fail read-back verification; VCP `DC` is effectively write-only (reads return `02`); writes to VCP `16`/`18`/`1A` can switch the preset to custom. Volume set over HID mirrors to VCP `62` where exposed. Prefer HID for extended functions and use DDC/CI only for standard brightness, input and volume when the HID endpoint is absent.

## Safety and Caveats

| Operation | Effect |
|---|---|
| Read `0040:` (0x40A) or `00960` (both unassigned) | HID stops responding or USB disconnects until power cycle on the MPG 491CQP class |
| Write `00280` (Adaptive-Sync) or `002:0` (screen size) | Monitor hang or dead USB interface until power cycle, model-dependent |
| Write `00800` (language) with out-of-list value | Can damage the monitor on some models; treat as read-only |
| Write `00840` | Factory reset of all OSD settings |
| Write `008>0` = Type-C | HID device and USB hub move to the Type-C host; only the OSD menu switches back |
| Write `00;10` (panel refresh) or `00;4x` | Screen goes dark for minutes while the OLED refresh runs |
| Write `00600` = PIP on | On some models brightness, response time, FreeSync and zero latency reset and are not restored by switching PIP off |
| Long command `5b001q…`; raw `01 B0`/`01 B4`/`01 D0` | Whole-state overwrite (build from a fresh read-back); raw binary records have unknown meaning and `01 D0` is a write — never send from a read-only client |

General rules: firmware does not range-check writes and offers no protection against unsupported accesses, so validate every value against the identified model's list before sending. Never scan the code space — even reads can hang the interface. Only access codes listed for the identified (`00140`, `00150`) pair. Serial reads (`00130`, `00131`) are private and must not be logged, stored or published; the USB serial string cannot substitute for identification because it is shared across units.
