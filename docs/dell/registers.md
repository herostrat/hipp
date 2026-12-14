# Dell

## Identification

- EDID manufacturer ID: `DEL` (Dell and Alienware share this ID).
- No vendor identification register; features are selected by the capabilities
  string: advertised `E0` values (`03` or `0F`, readback likely supported-bits mask), `EA(..)` selectors, `F4` advertised
  values, `F6(..)` webcam selectors, `EF(..0F..)` multi-monitor sync.
- Firmware version: `FD`, read-only. `FE` is the ISP firmware version; never write.
- HDR preset entry varies by model: HDR presets via `F0`, Smart HDR via `EA`
  selector `FE`, or Smart HDR via `F4` range `40-4F`; HDR status is `F2` bit 6.

## Registers

### Vendor-specific

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `60` | Dell Input Source | `rw` | `01` VGA1, `02` VGA2, `03` DVI1, `04` DVI2, `0F` DP1, `10` mDP1, `11` HDMI1, `12` HDMI2, `13` DP2, `14` mDP2, `15` HDMI3, `16` HDMI4, `17` DP3, `18` mDP3, `19` Thunderbolt1, `1A` Thunderbolt2, `1B` USB-C1, `1C` USB-C2, `1D` USB-C3, `1E` USB-C4; `80`/`81` USB comm from USB-B1/B2, `82-85` USB comm from USB-C1-C4; disruptive |
| `62` | Speaker Settings | `rw` | Packed status, enable and mute fields; low byte `FF` mute, `FE` unmute (high byte kept); bit 14 enable, bit 15 lock |
| `66` | Ambient Light Sensor Bitfield | `rw` | Bits 1-0 auto brightness (`02` on, `01` off), bit 4 auto color temp, bit 5 sync primary, bits 7-6 range; auto brightness only while HDR is off; caps `00F2`/`0F02` full ALS, `00D2`/`0D02` without primary, `0012`/`0102` without sensor |
| `69` | Audio Profile | `rw` | `20` Standard, `21` Voice, `22` Movie, `23` Game, `24` Music, `2F` Custom |
| `8D` | Microphone Mute | `rw` | Low byte: `01` Mute, `02` Unmute; bit 14 enable, bit 15 lock |
| `DC` | Dell Preset (Base) | `rw` | Write presets here, via `F0`, or via `14`: `00` Standard, `02` Multimedia, `03` Movie, `04` Nature, `05` Game/Game1, `06` Sport. `E2` reports a different readback index (see `E2`). |
| `E0` | Idle / Energy Bitfield | `rw` | Bits 1-0: `00` off, `01` ReduceBrightness, `02` ScreenSaver; bit 2 energy saver, bit 3 lock; only bits within the advertised value list (caps `03` = bits 0-1, `0F` = bits 0-3; likely a supported-bits mask; readback for `0F` only); disruptive |
| `E1` | Suspend Monitor | `action` | No value defined |
| `E2` | Active Preset Readback | `status` | `00` Standard, `01` Multimedia, `02` Movie, `03` Nature, `04` Game/Game1, `05` Sport, `06` Text, `07` Adobe RGB, `08` xvMode, `09` DICOM, `0A` CAL1, `0B` sRGB, `0C` 5000K, `0D` 5700K, `0E` Warm, `0F` 6500K, `10` 7500K, `11` 9300K, `12` Cool, `13` 10000K, `14` Custom Color, `15` CAL2, `16` CAL3, `18` Metro, `19` Paper, `1A` Rec.709, `1B` DCI-P3, `1C` Rec.2020, `1D` ComfortView, `1E` Game2, `1F` Game3, `20` FPS, `21` RTS, `22` RPG, `23` Movie HDR, `24` Game HDR, `25` Standard HDR, `26` Vivid HDR, `27` Desktop, `28` Reference, `29` Multiscreen Match, `2A` Adobe RGB 1 (D65), `2B` Adobe RGB 2 (D50), `2C` Custom 1, `2D` Custom 2, `2E` Custom 3, `2F` Sports Game, `30` Custom Color HDR, `31` HDR Peak 1000, `3A` DisplayHDR, `3B` HDR10, `3C` HLG, `3D` Display P3, `3E` Dark, `3F` Game, `40` Bright, `41` HDR Preview, `7F` Presets Disabled; never write, write presets via `DC`/`F0`/`14` |
| `E3` | Dark Stabilizer / SpectraView Engine | `rw` | Toggle |
| `E4` | Uniformity Compensation | `rw` | `00` Off, `01` On/High, `02` Low |
| `E5` | PIP/PBP Video Swap | `action` | `F001` swap main with sub-window 1, `F002` sub-window 2, `F003` sub-window 3; only while `E9` is a PIP/PBP mode |
| `E7` | USB Upstream Association | `action` | `FF00` switch to next USB upstream port; moves keyboard/mouse (KVM) |
| `E8` | PIP/PBP Sub-Window Inputs | `rw` | Three 5-bit input codes (Dell `60` table): bits 0-4 sub-window 1, bits 5-9 sub-window 2, bits 10-14 sub-window 3; only while `E9` is a PIP/PBP mode |
| `E9` | PIP/PBP Mode | `rw` | `00` Off, `01` Toggle PIP size, `02` Toggle PIP position, `21` PIP Small, `22` PIP Large, `23` PBP 2H, `24` PBP 2H Fill, `25` 2H 30/70, `26` 2H 70/30, `27` 2H 20/80, `28` 2H 80/20, `29` 2H 25/75, `2A` 2H 75/25, `2B` 2H 26/74, `2C` 2H 74/26, `2D` 2H 33/67, `2E` 2H 67/33, `2F` PBP 2V, `31` PBP 3 Windows L1R2, `32` L2R1, `33` T1B2, `34` 3 Columns, `35` T2B1, `41` PBP Quad, `42` PBP 4 Columns; disruptive |
| `EA` | Dell Customize | `selector` | Multiplexed; selectors `F6`, `F8`, `FA`, `FE` (see Selector registers); only selectors listed in caps `EA(..)` |
| `EB` | Accessory Module Command | `unknown` | No known read or write path |
| `EC` | Game Eye / Vision Engine | `rw` | Low nibble active mode: `00` Off, `01` NightVision, `02` ClearVision, `03` BinoVision, `04` ThermalVision (ChromaVision), `05` Steady, `06` Crosshair; high byte support bitmask, bit n = mode n available; only modes whose bit is set |
| `ED` | Vision Engine Adjustment | `unknown` | No known read or write path |
| `EE` | USB Uplink Ports | `ro` | One 4-bit code per port: `0` USB-B1, `1` USB-B2, `8` USB-C1, `9` USB-C2, `A` USB-C3, `B` USB-C4, `C` Thunderbolt1, `D` Thunderbolt2 |
| `EF` | Multi-Monitor Sync | `rw` | Supported when caps list `EF(..0F..)` |
| `F0` | Dell Preset (Extended / HDR) | `rw` | Write presets here, via `DC`, or via `14` (write codes; `E2` readback numbering differs): `01` Text, `02` Adobe RGB, `03` xvMode, `04` DICOM, `05` CAL1, `06` CAL2, `07` Metro, `08` Paper, `09` Rec.709, `0A` DCI-P3, `0B` Rec.2020, `0C` ComfortView, `0D` Game2, `0E` Game3, `0F` FPS, `10` RTS, `11` RPG, `12` Multiscreen Match, `13` Sports Game, `16` CAL3, `21` Adobe RGB 1 (D65), `22` Adobe RGB 2 (D50), `30` Standard HDR, `31` Movie HDR, `32` Game HDR, `33` Vivid HDR, `34` Desktop, `35` Reference, `36` DisplayHDR, `37` HDR10, `38` HLG, `39` Custom Color HDR, `3A` HDR Peak 1000, `3D` Bright, `3E` Dark, `3F` Game, `41` HDR Preview, `A1` Display P3, `C1` Custom 1, `C2` Custom 2, `C3` Custom 3 |
| `F1` | Feature Support Bits | `ro` | Bitfield; meanings not defined |
| `F2` | Feature and Status Bits | `ro` | `001` DCR, `002` EnergySmart, `004` SVE, `008` ZonalColorSpace, `010` CEA_YUV, `020` PresenceSensor, `040` HDR, `080` MonitorBusy, `100` iMST, `200` ContrastEnable |
| `F4` | Gaming Features | `selector` | Multiplexed by value range, only advertised values: `00-1F` Game Enhance (`10` Off, `11` Frame rate, `12` Display alignment, `13-17` Timer 30/40/50/60/90 min), `20-2F` Response Time (`20` Extreme, `21` SuperFast, `22` Fast, `23` Normal), `30-3F` Dark Stabilizer (`30` Level0, `31` Level1, `32` Level2, `33` Level3), `40-4F` Smart HDR (`40` Off, `41` Desktop, `42` MovieHDR, `43` GameHDR, `44` DisplayHDR600, `45` CustomColorHDR, `46` HDRPeak1000), `A0-AF` Dolby Vision (`A0` Off, `A1` Bright, `A2` Dark, `A3` Game); Dolby query: write `4F`, read `4E` = active |
| `F6` | Webcam Settings | `selector` | Multiplexed; only on models with a built-in camera (see Selector registers) |
| `FD` | Dell Firmware Version | `ro` | |
| `FE` | ISP Firmware Version | `ro` | Firmware path; never write |

### Selector registers

Write the selector (`<selector>FF`) first, then read or write the value.
Only selectors listed in the capabilities string are usable.

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `EA/F6` | Dolby Vision (via `EA`) | `selector` | `F600` Off, `F601` On, `F60E` Disabled |
| `EA/F8` | USB-C prioritisation / dual resolution (via `EA`) | `selector` | `F800` High Resolution, `F801` High Data Speed, `F810` FHD, `F811` 4K |
| `EA/FA` | Privacy/presence (via `EA`) | `selector` | `FA00` Off, `FA01` Level1, `FA02` Level2, `FA03` Level3, `FAFF` Always On |
| `EA/FE` | Smart HDR (via `EA`) | `selector` | `FE00` Off, `FE01` On, `FE0E` Disabled |
| `F6/FC` | Webcam state (via `F6`) | `selector` | `FC00` Enable, `FC01` Disable |
| `F6/FD` | Webcam blur (via `F6`) | `selector` | `FD00` Off, `FD01` Portrait blur, `FD02` Standard blur |
| `F6/FE` | Background-blur settings (via `F6`) | `ro` | Raw, read-only two-step read (`F6=FEFF`) when caps list `FE`; never write |

On `EA`, a low byte of `0E` (`xx0E`) means the function is disabled in the
current state.

### Standard-address overrides

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `14` | Color Preset | `rw` | `01` sRGB, `02` Display Native, `03` 4000K, `04` 5000K, `05` 6500K, `06` 7500K, `07` 8200K, `08` 9300K, `09` 10000K, `0A` 11500K, `0B` 5700K/Warm, `0C` Custom Color 1, `0D` Custom Color 2 |

## Model selection

- One vendor layer (`DEL`); there is no family or model register table.
  Capabilities decide which registers, selectors and values are usable.
- Dell and Alienware share EDID `DEL`; Alienware models carry the `AW` model
  prefix (alias `Alienware <model>`).
- Model-dependent differences are advertised, not name-selected: `E0` mask
  (`03`/`0F`), `EA` selectors and `F4` ranges, `F6` webcam (built-in camera
  only), and the HDR mechanism (`F0` HDR presets, `EA/FE` Smart HDR, or `F4`
  Smart HDR range).

## Quirks and safety

- Never write `FE` (ISP firmware), `E2` (preset readback; write via
  `DC`/`F0`/`14`), the read-only registers `EE`, `F1`, `F2`, `FD`, or `F6/FE`.
  `EB` and `ED` have no known read or write path; do not write them.
- Selector registers `EA` and `F6`: write the selector first, then access the
  data. Use only selectors listed in caps `EA(..)` / `F6(..)`; on `EA`, `xx0E`
  means disabled in the current state.
- `E0`: write only bits within the advertised mask (`03` or `0F`).
- `E5` and `E8` are effective only while `E9` is a PIP/PBP mode; `E9` mode
  switches may briefly interrupt DDC/CI. `E7` moves KVM to the next USB
  upstream port. `60` input switches are disruptive.
- `66` auto brightness applies only while HDR is off.
- `EC`: write only modes whose bit is set in the high-byte support mask.
- `F4`: write only advertised values; Dolby Vision query is write `4F`, then
  a readback of `4E` means active.
