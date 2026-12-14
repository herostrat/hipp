# AOC

## Identification

- EDID manufacturer ID `AOC` (AOC, AGON) or `EPI` (Envision); both use the same TPV register stack.
- The extended capabilities entries `F8E1xx(..)` and `E2A0xx(..)` select these pages. There is no per-model register table.
- `E2` and `F8` are page prefixes, not standalone features.

## Registers

### Standard addresses

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `14` | Color Preset | rw | 1 sRGB, 2 Native, 4 5000K, 5 6500K, 6 7500K, 7 8200K, 8 9300K, 10 11500K, 11 User RGB, 14 Adobe RGB. |
| `60` | Input Source | rw | 15 DP1, 16 DP2, 17 HDMI1, 18 HDMI2, 19 HDMI3, 21 USB-C1, 22 USB-C2. Disruptive. |
| `72` | Gamma | rw | Byte-swapped: SH = mode, SL = payload (see Quirks). |
| `D6` | Power Mode | rw | 1 On, 2 Standby, 3 Suspend, 4 Sleep With No LED, 5 Sleep Manual Power On. Disruptive. |
| `DC` | Display / Game Mode | rw | 0 Off, 11 FPS, 12 RTS, 13 Racing, 14-16 Gamer 1-3, 128 Standard, 129 Text, 130 Reading, 131 Internet, 132 Movie, 133 Sports, 134 Photographer, 135-137 HDR Picture/Movie/Game, 138-140 PM FPS/RTS/Racing, 141 DMode, 142 Uniformity, 143 Reset Color, 144 HDR Off, 145 HDR Display, 146 HDR Picture, 147 HDR Movie, 148 HDR Game, 149 HDR Native, 176 Eco Mode. |

### Manufacturer and page-prefix codes

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `E2` | Prefix for `E2A0` items | selector | Extended-page prefix; not a standalone feature. |
| `F8` | Prefix for `F8E1` items | selector | Extended-page prefix; not a standalone feature. |
| `F1`, `F3`, `F4`, `FE` | OP_*_NULL opcodes | unknown | Null opcodes; function and access not established. |
| `E6`, `FF` | OP_*_NULL opcodes | unknown | Null opcodes; function and access not established. |
| `F2` | Power LED | unknown | Named in the opcode enum; access not established. |

### `F8E1` page

Extended capabilities advertise these items as `F8E1xx(..)`; addressing uses page `F8`, item page `E1`, and the item byte.

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `F8E1:00` | Extended-feature support mask | ro | Bits: 0x0001 ECO/Preset (11), 0x0002 Gamma (12), 0x0004 DCR (13), 0x0008 DCB Mode (08), 0x0010 Overdrive (51), 0x0020 HDR Mode (52), 0x0040 LED Color (53), 0x0080 LED Intensity (54), 0x0100 Low Input Lag (55), 0x0200 USB Charging (56), 0x0400 Game Color (57), 0x0800 Shadow Control (58), 0x1000 Low Blue Mode (59), 0x2000 Light FX (60), 0x4000 Dial Point (5A), 0x8000 Frame Counter (5B). DCB also covers Demo (26); Light FX covers 61-68. ClearVision (14) has no bit. |
| `F8E1:08` | DCB Mode | unknown | 0 Off, 33 Full Enhance, 34 Nature Skin, 35 Sky Blue, 36 Green Field, 37 Auto Detect. |
| `F8E1:11` | Preset / ECO Mode | rw | 0 Standard, 1 Text, 2 Internet, 3 Game, 4 Movie, 5 Sport, 6 Reading, 7 Uniformity. |
| `F8E1:12` | Gamma | rw | 0 Gamma 1, 1 Gamma 2, 2 Gamma 3, 3 Gamma 4, 4 Gamma 5. |
| `F8E1:13` | DCR | rw | 0 Off, 1 On. |
| `F8E1:14` | ClearVision | rw | 0 Off, 1 Weak, 2 Medium, 3 Strong. |
| `F8E1:26` | DCB Demo | unknown | Value encoding not established. |
| `F8E1:51` | Overdrive | rw | 0 Off, 1 Weak, 2 Medium, 3 Strong, 4 Boost. |
| `F8E1:52` | HDR Mode | ro | Read-only table selected by reported maximum. Max 0-1: 0 Disabled, 1 Auto. Max 3: 0 Off, 1 HDR Picture, 2 HDR Movie, 3 HDR Game. Other maxima: 0 Off, 1 HDR Display, 2 HDR Picture, 3 HDR Movie, 4 HDR Game, 5 HDR Color, 6 HDR Peak. |
| `F8E1:53` | LED Color | unknown | 0 Red, 1 Green, 2 Blue. |
| `F8E1:54` | LED Intensity | unknown | 0 Off, 1 Low, 2 Medium, 3 Strong. |
| `F8E1:55` | Low Input Lag | unknown | |
| `F8E1:56` | USB Charging | unknown | |
| `F8E1:57` | Game Color | rw | Continuous. |
| `F8E1:58` | Shadow Control | rw | Continuous. |
| `F8E1:59` | Low Blue Mode | rw | 0 Off, 1 Multimedia, 2 Internet, 3 Office, 4 Reading. |
| `F8E1:5A` | Dial Point | rw | 0 Off, 1 On, 2 Dynamic. |
| `F8E1:5B` | Frame Counter | rw | 0 Off, 1 Top Right, 2 Bottom Right, 3 Bottom Left, 4 Top Left. |
| `F8E1:60` | Light FX Intensity | unknown | 0 Off, 1 Low, 2 Medium, 3 Strong. |
| `F8E1:61` | Light FX Mode | unknown | Table selected by reported maximum. 12: Static, Simple Shift, Gradient Shift, Simple Filling, 1-Way Filling, 2-Way Filling, Breathing, Motion Point, Zoom, Discolor, Water Wave, Flashing, Demo. 13: Audio, then the 12 table shifted by one. 14: Audio 1, Audio 2, Static, Dark Point Sweep, Gradient Shift, Spread Fill, Drip Fill, Spreading Drip Fill, Breathing, Light Point Sweep, Zoom, Rainbow, Wave, Flashing, Demo. 15: 0 LoL, 1 Audio 1, 2 Audio 2, 3 Static, 4 Dark Point Sweep, 5 Gradient Shift, 6 Spread Fill, 7 Drip Fill, 8 Spreading Drip Fill, 9 Breathing, 10 Light Point Sweep, 11 Zoom, 12 Rainbow, 14 Wave, 15 Flashing, 16 Demo (13 unused). Other maxima give no option list. |
| `F8E1:62` | Light FX Pattern | unknown | 0 Red, 1 Green, 2 Blue, 3 Rainbow, 4 User-defined. |
| `F8E1:63`-`68` | Light FX foreground/background RGB | unknown | 63-65 foreground R/G/B, 66-68 background R/G/B. |
| `F8E1:69` | Resolution Notice | rw | 0 Off, 2 On. |
| `F8E1:6A` | Smart Power | rw | 1 On, 4 Off With Recovery, 5 Off. Disruptive. |
| `F8E1:6C` | Input Auto Source | ro | 0 Off, 1 On. Advertised values only. |
| `F8E1:71`-`76` | Saturation R/Y/G/C/B/M | unknown | |
| `F8E1:78`-`7D` | Hue R/Y/G/C/B/M | unknown | |

### `E2A0` page

Extended capabilities advertise these items as `E2A0xx(..)`; addressing uses page `E2`, item page `A0`, and the item byte.

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `E2A0:06` | SharpShooter Size | unknown | 0 1.0, 1 1.5, 2 2.0, 3 Off. |
| `E2A0:12` | USB-C Mode | rw | 0 USB 2.0, 1 USB 3.2. Disruptive. |
| `E2A0:13` | USB Standby Mode | unknown | 0 Off, 1 On. |
| `E2A0:18` | Local Dimming | rw | 0 Off, 1 On, 2 Weak, 3 Medium, 4 Strong. |
| `E2A0:20` | Color Space | rw | 0 Panel Native, 1 NTSC, 2 sRGB, 3 Adobe RGB, 4 DCI-P3, 5 Rec.2020, 6 Rec.709, 7 Dmode, 8 Rec.2020 HDR, 9 DCI-P3 HDR, 10 Off, 11 On, 12 Adobe RGB D50, 13 DCI-P3 D50, 14 Display P3; 128-138 CMR sRGB, Display P3, Display DCI-P3, Display DCI-P3 D50, Adobe RGB, Adobe RGB D50, Rec.2020, Rec.709, Rec.2020 HDR, DCI-P3 HDR, Custom Mode. |
| `E2A0:21` | Daisy Chain | unknown | 0 Off, 1 Clone, 2 Extend. |
| `E2A0:34` | Pixel Orbiting | unknown | 0 Off, 1 Weak, 2 Medium, 3 Strong, 4 Strongest. |
| `E2A0:35` | Screen Saver (OLED) | unknown | 0 Off, 1 On, 2 Slow, 3 Fast; never write. |
| `E2A0:36` | Pixel Refresh | unknown | 0 Off, 1 On. |
| `E2A0:40` | Adaptive Sync | rw | 0 Off, 1 On. Disruptive. |
| `E2A0:43` | Auto Warning | unknown | 0 Off, 1 On. |
| `E2A0:45` | Shadow Boost | rw | 0 Off, 1 Level 1, 2 Level 2, 3 Level 3, 4 Dynamic. |
| `E2A0:46` | LEA | unknown | 0 Off, 1 On. |
| `E2A0:4C` | Multi Logo Protection (OLED) | unknown | No value enum; never write. |
| `E2A0:4D` | Boundary Dimmer (OLED) | unknown | No value enum; never write. |
| `E2A0:4E` | Taskbar Dimmer (OLED) | unknown | No value enum; never write. |
| `E2A0:4F` | Thermal Protection (OLED) | unknown | No value enum; never write. |
| `E2A0:61` | Auto Pixel Refresh (OLED) | unknown | No value enum; never write. |

## Model selection

One common register set applies to all AOC/AGON/Envision displays. Feature visibility follows either the capabilities-derived `F8E1`/`E2A0` entries or the `F8E1:00` mask; the two paths are never merged. OLED items are additional model features.

## Quirks and safety

- Gamma byte swap: MCCS puts the absolute value in SH and the mode in SL; AOC reverses them. Read the mode from SH and the payload from SL. The verified reply `0x0078` (SH=00, SL=78) corresponds to OSD gamma 2.2 (`1 + SL/100`); other SH modes are not decoded.
- `60` input, `D6` power, `E2A0:12` USB-C, `E2A0:40` Adaptive Sync and `F8E1:6A` Smart Power are disruptive.
- OLED items (E2A0:35, 4C-4F, 61), all `unknown` items and reserved/null opcodes are never write. Standard reset codes 04/05/08 are never write.
