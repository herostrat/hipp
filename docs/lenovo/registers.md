# Lenovo

## Identification

- EDID manufacturer `LEN` (ThinkVision, Legion and consumer models) selects the Lenovo layer.
- Model match: `LEN` + model name (optional `Lenovo`/`ThinkVision`/`Legion` prefix, case-insensitive) + 4-digit machine type + minimum firmware.
- Vendor codes are advertised in capabilities in range `E0-FF`; only advertised codes/values are used.
- Firmware version: `C9` as `SH.SL`, checked against the variant `fw_min`.
- `EB` (read-only) names the active picture-mode group: `00` Scenario (`DC`), `01` Color Preset (`14`), `02` Game Mode (`F9`). Read `EB` before interpreting `DC`/`14`/`F9`.
- Standard MCCS codes keep their standard meaning except the Lenovo value tables for `04,14,60,72,86,A4,A5,C6,CC,D6` below.
## Registers

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `04` | Restore Factory | `wo` | `01` restore factory settings (destructive) |
| `14` | Color Preset | `rw` | `01` sRGB, `02` Display Native, `05` Reddish 6500K, `06` Neutral 7500K, `08` Bluish 9300K, `0B-0D` Custom1-3, `0E` BT.709, `0F` DCI-P3, `10` BT.2020, `11` Adobe RGB, `12` Low Blue Light, `13` DICOM |
| `60` | Input Source | `rw` | Lenovo numbering, `SL` main source: `0F` DP1, `10` DP2, `11-1F` HDMI1-15, `21-2F` DP3-17, `31-3F` USB-C1-15, `41-4F` VGA1-15, `51-5F` USB-B1-15, `03-04` DVI1-2, `61-6F` DVI3-17, `E0` TIO Flex, `FE` Auto; `SH` carries a second source (PIP/PBP window) |
| `72` | Gamma | `rw` | 16-bit; `SH` is the gamma preset index |
| `86` | Display Scaling | `rw` | `01` No scaling, `02` Full Screen, `05` Original AR, `0B` 4:3, `0F` 16:9, `10` 16:10 |
| `95` | Window Position TL_X | `rw` | PIP window top-left X, 16-bit word |
| `96` | Window Position TL_Y | `rw` | PIP window top-left Y, 16-bit word |
| `97` | Window Position BR_X | `rw` | PIP window bottom-right X, 16-bit word |
| `98` | Window Position BR_Y | `rw` | PIP window bottom-right Y, 16-bit word |
| `A4` | Window Mask Control | `action` | `0000` Hide, `FFFF` Display |
| `A5` | Window Select | `action` | `0000` Close PIP/PBP, `0100` PIP window, `0200` PBP window |
| `C6` | Application Enable Key support | `ro, direct read blocked, never write` | `0043` is the defined supported marker; no direct read path. The 19-byte enable key is per-variant data (see Model selection), not a `C6` reply |
| `C9` | Firmware Version | `ro` | `SH.SL` |
| `CC` | OSD Language | `rw` | `02` English, `03` French, `04` German, `05` Italian, `06` Japanese, `09` Russian, `0A` Spanish, `0D` Chinese (simplified) |
| `D6` | Power Mode | `rw` | `01` On, `04` Standby, `05` Off |
| `DC` | Scenario Mode | `rw` | `00` Panel Native, `01` Image Creation, `03` Digital Cinema, `05` Video Creation, `06` Low Blue Light, `07` Web Browsing, `08` Gaming, `09` Professional Image; enabled by key feature `User Scenario(0xDC)` |
| `E0` | Over Drive | `rw` | `00` Off, `01` Normal, `02` Extreme, `03-07` Level1-5; enabled by key feature `Over Drive(0xE0)` |
| `EA` | Dynamic Contrast Ratio | `rw` | `00` Off, `01` On; On locks brightness/contrast (see `FA`) |
| `EB` | Active picture-mode group | `ro` | `00` Scenario Mode (`DC`), `01` Color Preset (`14`), `02` Game Mode (`F9`) |
| `EC` | USB Charge | `rw` | `SL`: `00` Off, `01` On; `SH`: `00` Auto, `01` Minimum, `02` Extreme, `03` Off; key-gated (`USB Charge(0xEC)` / Smart Power) |
| `ED` | Upstream USB Source/Speed | `rw` | `SL`: `31-3F` USB-C1-15, `51-5F` USB-B1-15; `SH`: `00` USB 3.1, `01` USB 2.0; can drop USB devices |
| `EF` | HDR | `rw` | `00` Off, `01` Auto, `02` HDR1000, `03` HLG, `04` Dolby Vision, `05` HDR, `06` HDR400, `07` HDR Game, `08` HDR Movie, `09` HDR Photo, `0A` Dolby Vision Bright, `0B` Dolby Vision Dark, `0C` HDR10, `0D` HDR sRGB, `0E` HDR Adobe RGB, `0F` HDR DCI-P3; key-gated `HDR(0xEF)` |
| `F0` | Audio Source | `rw` | Same numbering as `60` for DP (`0F,10,21-2F`), HDMI (`11-1F`) and USB-C (`31-3F`); `FE` Auto |
| `F1` | Color Preset for PIP/PBP window | `rw` | As `14`: `01,02,05,06,08,0B-11` (no Low Blue Light/DICOM) |
| `F2` | PIP/PBP Swap | `action` | `00` Disable window, `01` Swap source (write `01`, wait 5 s), `03` Leave full-screen mode |
| `F4` | PIP Size | `rw` | `0-100`; reads may need polling |
| `F5` | PBP Control | `rw` | `SL`: `00` Off, `01` Right, `02` Left, `03` Top, `04` Bottom; `SH`: `00` Off, `01` 1:1, `02` 2:1, `03` 1:2, `04` 3:1 |
| `F6` | Lock Monitor | `rw` | Bit0 display lock, bit1 OSD lock, bit2 USB lock; bit set = locked; never set lock bits from a generic client |
| `F7` | Monitor Features data | `unknown, never write` | Data register for `F8`; direct read blocked, meaningful only after an `F8` selector write |
| `F8` | Monitor Feature Index | `selector, never write` | Selector for `F7`; sub-items below |
| `F9` | Game Mode | `rw` | `00` Off, `01` FPS1, `02` FPS2, `03` RCG, `04` RTS, `05` Game1, `06` Game2, `07` MOBA, `08` ACT, `09` RPG, `0A` Standard; gaming models, key-gated `Game mode` |
| `FA` | Mutex Test | `selector, never write` | Feature-conflict query; sub-items below |
| `FB` | Gaming Dashboard Control 1 | `unknown, never write` | No values defined |
| `FC` | Gaming Dashboard Control 2 | `unknown, never write` | No values defined |
| `FD` | Read Hardware ID | `ro, never write` | Direct read blocked; `SH>>4` (upper nibble) is the hardware revision |
### F8 -> F7 selector

Write `F8` = 16-bit index (low byte feature, high byte sub-item), wait 50 ms, then get/set `F7`. Use an index only when capabilities list it under `F8` and the enable key enables the page. Every `F7` read is a write.
| Subcode | Name | Values / meaning |
|---|---|---|
| `01` | Sync technology | `00` none, `01` FreeSync, `02` G-Sync, `03` G-Sync compatible, `04` FreeSync+G-Sync compatible; Get |
| `02` | Monitor size | raw, Get as `SH.SL` inch |
| `03` | Traffic light | `00` Off, `01` Auto, `02` Busy (red), `03` Free (green); Get |
| `04` | Charge power | raw, Get, watts in `SL` |
| `05,0C,0E-10,12,13,17,1A,1B,1E` | Smart Energy; Energy Saving; Smart Audio; Face Tracking; Auto-alarm; vPro; Smart Light; Audio Smart Switch; Overclock; Touch Enablement; Smart Eco | `00` Off, `01` On each; Get |
| `06` | Daisy Chain | `00` Off, `01` On, `02` Auto, `03` DisplayPort, `04` USB-C; Get |
| `07` | KVM binding enable | `00` Disabled, `01` Enabled; Get/Set |
| `08` | Switch KVM | Set `F7=00` to switch |
| `09,0A` | Reserved | `unknown` |
| `0B` | DP Select | `00` DP1.2, `01` DP1.4, `02` DP1.1; Get |
| `0D` | USB Select | `00` USB2.0, `01` USB3.0, `02` USB3.2; Get |
| `11` | Waken on Touch | `00` Off, `01` On; Get/Set, wait 1500 ms after Set |
| `14` | eKVM | `00` Off, `01` On, `02` Keyboard On, `03` Mouse On; Get |
| `15` | True Split | `00` Off, `01` On; Get/Set |
| `16,18` | LAN Indicator; Light Control | `00` Off, `01` On; access `unknown` |
| `19` | Light Control Range | raw; `unknown` |
| `1C` | Current resolution | raw, Get; `%dx%d` format does not fit a 16-bit value, encoding unclear |
| `1D` | Light Control effect | `00` Off, `01` Breathing, `02` Flashing, `03` Marquee, `04` Rainbow wave, `05` Fireworks, `06` Starry Sky, `07` Rhythm; Set |
| `1F-21` | Sitting Reminder; Distance Warning; Ambient Light Detection | raw; Get |
| `0107,0207` | KVM video/USB source for PC1/PC2 | raw packed word (USB-B1/USB-C1/USB-C2 sources); Get/Set (`0207` Set only) |
| `0109,010A` | Game1/Game2 contrast+brightness | raw two bytes (contrast, brightness); Get/Set |
| `0209,020A` | Game1/Game2 overdrive+saturation | raw two bytes; overdrive `00` Off, `01` Normal, `02` Extreme, `03-06` Level1-4; Get/Set |
| `0309,030A` | Game1/Game2 gamma | raw; `SH` = gamma preset index; Get/Set |
| `0409,040A` | Game1/Game2 overdrive | `00` Off, `01` Normal, `02` Extreme, `03-06` Level1-4; Get/Set |
| `0113,0213,0313,0413` | Smart Light range; scenario mode; scenario value; adjust mode | raw; Get/Set except `0213,0413` Get |
| `011D,021D,041D,051D,061D` | Light Control effect sub-items 1/2; colour mode; parameters | `041D`: `00` Default, `01` Specified, `02` Random; others raw |
### FA mutex query

Write `FA = code<<8`, wait 50 ms, read `FA`. Reply `(code<<8)|01` = blocked by another setting; brightness also accepts `0001`/`1001`.
| Subcode | Name | Values / meaning |
|---|---|---|
| `10,12,14,86,A5,DC,E0,EA,EC,EF,F7,F9` | Brightness; Contrast; Color Gamut; Display Scaling/Smart Power; PIP/PBP; User Scenario; Over Drive; Dynamic Contrast; USB-C Charging; HDR; `F7` feature; Game Mode | Query codes only; blocked reply per code above |
## Model selection

- Match on `LEN` + model name + machine type; a variant applies only at or above its `fw_min`.
- Enable key: 19-byte hex (38 hex characters), `key_version 3`; byte 0 = `03`, byte 1 = UI class (`00` consumer, `01` commercial, `02` gaming). Remaining bits enable register pages and `F7`/`F8` functions.
- The same model name can have several machine types, firmware minimums or keys, including scaler variants; all variants use the same register tables above.
- Vendor reads require advertisement in the `E0-FF` capability range; only advertised values and enabled pages are valid.
- Full per-variant table (model, machine type, enable key, minimum firmware, UI class, scaler variants): `hipp/profiles/layers/lenovo/vendor.json` (`models[].metadata.details.variants`).

## Quirks and safety

- `F8`/`F7`: a plain `F7` read is blocked (`echo`); every selected read first writes `F8`. Never write `F8` values or unadvertised/non-enabled indices.
- `FA` write effect is unknown: never send `FA` except the documented conflict query, and only when needed to decide whether a feature is blocked.
- Never write `FB,FC,FD` or lock bits in `F6`. `FD` may identify the unit; only `SH>>4` is the hardware revision.
- Destructive/disruptive: `04` factory restore, `D6` power off/standby, `60` input switch, `ED` upstream USB/speed (drops USB devices), `EC` charging, `EF` HDR (may blank), `F2/F4/F5` window layout, `F8` Daisy Chain/KVM/DP/USB Select/vPro/eKVM/Overclock.
- `EA=01` (DCR) locks brightness/contrast; check with `FA` codes `10`/`12` before writing them.
- Timings: `F8` selector 50 ms, `F8 11` Set 1500 ms, `F2` swap 5 s; `F4` reads may need polling.
- Y25-30 key contains letter `O` (`...DF00COC5...`); decode `O` as `0`.
- `F8 1C` resolution encoding and byte order of Game1/Game2 packed words are unclear; treat those values as raw.
