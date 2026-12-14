# Samsung

## Identification

- EDID manufacturer: `SAM`.
- Platform is selected from the capabilities string (`model()` / capability tokens), not the product name:
  - `LEMON`: token `LEMON` or `LEMON<yy>V<n>`; `60` must be advertised. Layers: `samsung.lemon`; exact tokens `LEMON23V2`, `LEMON23V3` extend it.
  - SyncMaster: `model()` is `PLUM`, `550`, or absent; excludes `SAMSUNGCMDS`, `FALCON`, `LS27R35`. Layer: `samsung.syncmaster` (extends `samsung.legacy`).
  - Legacy: no `LEMON` token. Layer: `samsung.legacy`.
  - FALCON: `model()` is exactly `FALCON`. Layer: `samsung.falcon` (extends `samsung.legacy`).
  - Unclassified: `SAM` fallback layer `samsung.unclassified`.
- Read-advertisement gating: LEMON = all addresses; SyncMaster = `01-04`, `07-0B`, `14`, `DB-DC`, `E0-FF` only when advertised. SyncMaster register definitions also require advertisement.

## Registers

### LEMON

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `04` | Reset all | `wo` | Write `F1`; direct read blocked; never write |
| `0A` | Eye Saver mode | `rw` | `00` Off, `01` Low, `02` High; never write |
| `14` | Color tone (repurposed) | `rw` | `00` Cool, `01` Standard, `02` Warm1, `03` Warm2, `04` Natural; never write |
| `2D` | Picture mode | `rw` | Index selected by `E4`. `E4=00`: `00-09` Entertain, Graphic, Eco, Game Standard, RPG, RTS, FPS, Sports, Original, Custom. `E4=01`: `00-0A` Dynamic, Standard, Eco, Movie, Game Standard, RPG, RTS, FPS, Sports, Original, Custom. `E4=10`: `100-10A` as PC list, except `103` DisplayHDR. Without a usable `E4` reply the index stays raw; never write |
| `2F` | Black Equalizer | `rw` | Continuous, `0-max` from reply; current `00FD` = unavailable; never write |
| `60` | Input source | `rw` | `03` DVI1, `04` DVI2, `0F` DP1, `10` DP2, `11` HDMI1, `12` HDMI2, `30` DP3, `31` DP4, `32` HDMI3, `33` HDMI4, `34` D-Sub1, `35` D-Sub2, `36` USB-C1, `37` USB-C2, `38` Thunderbolt1, `39` Thunderbolt2; advertised values only; never write |
| `87` | Sharpness | `rw` | Continuous; never write |
| `CC` | OSD language | `rw` | Language code; never write |
| `E0` | White balance reset | `wo` | Read returns `00`/`01` only, no established meaning; never write |
| `E1` | Adaptive Picture | `rw` | `00` Off, `01` On, `FD` unavailable; never write |
| `E2` | PIP/PBP | `rw` | Read `SL`: bit0 on/off, bits1-3 mode (`0` PBP 1:1, `1` PBP 2:1, `2` PBP 1:2, `3` PBP 1:1:1, `4` PBP 2:1:1, `5` PBP 1:2:1, `6` PBP 1:1:2, `7` PIP), bits4-5 PIP size index, bits6-7 PIP position index; `SH` bits0-1/2-3 supported sizes, bits4-5 PIP/PBP supported (order unresolved). Write commands differ: `00` Off, `01` On, `02` PBP mode, `03-05` PBP 1:1/2:1/1:2, `10` PIP mode, `11-13` PIP size 1-3, `14-17` PIP position 1-4; never write |
| `E3` | PIP/PBP source | `rw` | Write: `SH` window (`00` main, `01` channel 1, `02` channel 2), `SL` source code (high nibble HDMI `0x`, DP `1x`, USB-C `2x`, Thunderbolt `3x`, DVI `4x`, D-Sub `5x`; low nibble port-1); swaps `1000` main-ch1, `2000` main-ch2, `3000` ch1-ch2. Read bit15 clear: `SL`=main, `SH&7F`=sub (same codes). Bit15 set: 5-bit indices bits0-4 main, bits5-9 ch1, bits10-14 ch2 (`0-3` HDMI1-4, `4-7` DP1-4, `8-9` USB-C1/2, `12-13` TB1/2, `16-17` DVI1/2, `20-21` D-Sub1/2); never write |
| `E4` | PC/AV mode | `status` | `00` PC, `01` AV, `10` PC (extended picture-mode list); selects the `2D` list |
| `E5` | Possible adjustment step | `ro` | Read alongside sharpness |
| `E7` | Unknown service sequence | `unknown` | Direct read blocked; never write |
| `E8` | PIP/PBP sound source | `rw` | `00` Main, `01` Channel 1, `02` Channel 2; never write |
| `EB` | Device information (Easy Box) | `selector` | Write selector, then read (plain read unusable): `A0` support check, `A1` enable, `A2` disable, `A3`/`A4` unknown, `B1` serial number, `B2` model code, `C1` generate virtual USB serial, `C2` get virtual USB serial; selector write changes device state; never write, do not publish returned serials |
| `ED` | Virtual aim point icon | `rw` | `SH=00`: `SL` `00` Off, `01` A red, `02` A blue, `03` A white, `04` B red, `05` B blue, `06` B white, `FD` unavailable; `07` reset-position command. `SH=01`: `SL` bits0-1, bits2-3 small enums, bits4-7 kept, meanings unresolved; never write |
| `EE` | Virtual aim point move | `action` | `00` Up, `01` Down, `02` Left, `03` Right; `04`/`05` begin/end around a move (inferred); never write |
| `EF` | Virtual aim point position | `rw` | —; never write |
| `F0` | Unknown function pair | `rw` | Read `SL` bits0-1 function 1, bits2-3 function 2; write `0100`+v (v `00-01`) / `0200`+v (v `00-02`); possible AI Upscaling / Dual Mode, assignment unresolved; never write |
| `F1` | KVM USB source | `rw` | Bits0-5, one bit per video input; bit-to-input assignment unresolved; never write |
| `F2` | Adaptive-Sync | `rw` | Read: low nibble status (`00` Off, `01` On), high nibble type (`0` Adaptive-Sync, `1` FreeSync); `FD` is a separate unavailable/deactivated state with no bitfields. Write `00` Off, `01` On; never write |
| `F3` | Response time | `rw` | `00` Standard, `01` Faster, `02` Extreme, `03` Extreme MBR; never write |
| `F8` | Lighting / CoreSync | `rw` | Read: bits0-1 lighting (`00` Off, `01` On), bit2 sync. Write: `00`/`01` Lighting Off/On, `10`/`11` CoreSync Off/On; never write |
| `F9` | Lighting effect | `rw` | `00` Aurora, `01` Aurora rotation, `02` Comet, `03` Static, `04` Rainbow, `05` Breathing; never write |
| `FA` | Lighting color | `rw` | 48 named colours, values unnamed here; never write |
| `FC` | MAPT status | `ro` | — |
| `FD` | Firmware auto update | `unknown` | Direct read blocked; never write |

### SyncMaster

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `01` | PIP (repurposed) | `rw` | `00` Off, `01` On; never write (MCCS degauss address) |
| `02` | PIP source (repurposed) | `rw` | `00` AV, `01` S-Video, `02` Component, `03` HDMI; never write |
| `03` | PIP size (repurposed) | `rw` | `00` Small, `01` Large, `02` PBP1, `03` PBP2; never write |
| `04` | PIP position (repurposed) | `rw` | `00` Bottom right, `01` Top right, `02` Top left, `03` Bottom left, `04` Middle right, `05` Top center, `06` Middle left, `07` Bottom center, `08` Center; never write (MCCS restore-factory address) |
| `07` | Six-axis colour reset | `wo` | Write `01` on PIP models; never write |
| `08` | Color Weakness mode (repurposed) | `rw` | Read: `00` Off, `01` Custom 1, `02` Custom 2. Write: `03` edit, `04` commit, `0F` reset; never write (MCCS restore-colour-defaults address) |
| `09` | Color Weakness channel 1 | `rw` | Continuous level, `0A` neutral; never write |
| `0A` | Color Weakness channel 2 | `rw` | Continuous level, `0A` neutral; never write |
| `0B` | Color Weakness channel 3 | `rw` | Continuous level, `0A` neutral; never write |
| `14` | Color preset (repurposed) | `rw` | Model-dependent. 9-step: `02` Normal, `03` Warm2, `04` Warm1, `07` Cool1, `08` Cool2, `09` Cool3, `0A` Cool4, `0B` Custom. 4-step: `02` Normal, `03` Warm, `0A` Cool, `0B` Custom. Generic mapping: `03-05` Warm, `07-0A` Cool, `0B` Custom. Some models use `E0` instead; advertised values only; never write |
| `60` | Input source | `rw` | Model-dependent; common write values `01` Analog, `03` Digital/DVI, `05` HDMI1, `06` HDMI2, `09` DP, `0F` DP (second DP), `F0` next input. Readback may differ from the write value; use the model table under Model selection; never write |
| `B0` | Settings store | `wo` | Write `01` to store settings; never write |
| `C6/C7` | Six-axis reset / private commands | `unknown` | Set VCP `C6` = six-axis colour reset (`01` on PIP models via `07`; `01`/`02` via `C6` otherwise). Private DDC/CI command `C6` (write sub-code) and `C7`/`C0` (read sub-code) are separate operations with low sub-codes `01-04`, `07-0B`; never write |
| `DB` | Image size | `rw` | `00` Normal/Auto (model-dependent), `04` Wide, `FD` use extended size `EB`; advertised values only; never write |
| `DC` | MagicBright / Picture Mode | `rw` | Model-dependent lists. A: `01` Text, `02` Internet, `03` Game, `04` Sport, `05` Movie, `06` Custom, `F0` Dynamic Contrast. B: `01` Standard, `02` Game, `03` Cinema, `06` Custom, `F0` Dynamic Contrast. C: `01` Dynamic, `02` Standard, `03` Movie, `04` Custom; advertised values only; never write |
| `E0` | Color preset (SyncMaster) | `rw` | Generic: `00` Custom, `01` Warm, `02` Cool, `03` Normal. 244T/245T use a 7-step list (see Model selection); advertised values only; never write |
| `E1` | Asset-management toggle | `rw` | `00` Off, `01` On; never write |
| `E2` | Auto source | `rw` | `00` Auto, `01` Manual; never write |
| `E8` | Customized key assignment | `rw` | `00` MagicBright/Picture Mode, `01` MagicColor/Color Innovation/Live Color, `02` Auto setup, `03` Source select, `04` Color tone/Response time, `05` Motion Plus, `06` Color effect, `07` Image size, `09` MagicAngle, `0A` Eco saving, `0B` MagicLux, `0C` Magic On/Off; never write |
| `E9` | Button lock | `rw` | `00` Unlocked, `01` Locked; never write |
| `EA` | Color effect | `rw` | `00` Off, `01` Grayscale, `02` Green, `03` Aqua, `04` Sepia; never write |
| `EB` | Extended image size | `rw` | Active when `DB=FD`: `00` 4:3, `01` 16:9, `02` Wide, `09` Just Scan/Screen Fit; never write |
| `EC` | MagicAngle | `rw` | `00` Off, `01` Lean back 1, `02` Lean back 2, `03` Standing, `04` Side, `05` Custom, `06` Group view (`05` = Group view on models without Custom); never write |
| `F0` | MagicColor / Color Innovation | `rw` | MagicColor: `00` Off, `01` Demo, `02` Full, `03` Intelligent. Color Innovation: `00` Brilliant, `01` Mild, `02` Custom, `03` Normal, `04` Demo; never write |
| `F1` | MagicLux | `rw` | `00` Sensor off, `01` Low, `02` Middle, `03` High; never write |
| `F2` | Gamma (SyncMaster) | `rw` | 3-mode models: `00` Mode 1, `01` Mode 2, `02` Mode 3; other models: continuous slider or 9-step scale (see Model selection); never write |
| `F3` | Response time | `rw` | `00` Standard/Normal/RTA off, `01` Faster/Mode 1/RTA on, `02` Fastest/Mode 2; never write |
| `F4` | Magic On/Off (presence timer) | `rw` | `00` Sensor off, `01` 1 minute, `02` 3 minutes, `03` 5 minutes; never write |
| `F5` | OSD lock | `rw` | `00` OSD enabled, `01` OSD locked, `02` MagicWizard set-up requested (read status), `03` first-start protocol probe only; never write |
| `F7` | Eco saving / MagicEco | `rw` | Model-dependent. `00` Off plus: `01` 100%, `02` 75%, `03` 50%; or `01` Low, `02` Middle, `03` High; or `02` Low, `03` High, `04` Auto; never write |
| `F8` | Screen orientation (MagicRotation) | `unknown` | Substitutes for MCCS `AA` on the `E0` colour-tone family; reads only; never write |
| `F9-FC` | MagicZone | `rw` | `F9` Brightness, `FA` Hue, `FB` Saturation, `FC` Sharpness; continuous `0-max` from reply; never write |
| `FE` | MagicZone reset | `wo` | Write `01`, then re-read `F9-FC` initial values; never write |

### Legacy / FALCON

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `2D` | Unknown (FALCON) | `unknown` | Read max/current `06`/`00`; no confirmed function or values; never write |
| `2F` | Unknown (FALCON) | `unknown` | Read max/current `0A`/`05`; no confirmed function or values; never write |
| `DB` | Screen size (G95NC) | `rw` | `00` Auto, `01` Wide, `02` 17-inch 4:3, `03` 19-inch 4:3, `04` 19-inch wide 16:10, `05` 21.5-inch wide 16:9, `06` 22-inch wide 16:10, `07` 23-inch wide 16:9, `08` 27-inch wide 16:9, `09` 29-inch wide 21:9; never write |
| `E0` | Unknown (FALCON) | `unknown` | Read max/current `05`/`02`; no confirmed preset names; readable, not a write-only reset; never write |
| `E5` | Unknown (FALCON) | `unknown` | Read max/current `01`/`00`; never write |
| `E6` | Unknown (FALCON) | `unknown` | Read max/current `00`/`00`; never write |
| `E7` | Unknown (FALCON) | `unknown` | Read max/current `00`/`00`; never write |
| `E9` | Unknown (FALCON) | `unknown` | Read max/current `01`/`00` (Odyssey G5); never write |
| `F3` | Possible response time (legacy generic) | `unknown` | `00` Standard, `01` Faster, `02` Fastest; prefer an exact product-code table; never write |
| `F7` | Unknown (FALCON) | `unknown` | Read max/current `03`/`00`; never write |
| `F8` | Lighting (G95NC) | `rw` | `00` Off, `01` Manual; never write |
| `F9` | Lighting effect (G95NC) | `rw` | `00` Aurora, `01` Aurora rotation, `02` Comet, `03` Static, `04` Rainbow, `05` Breathing; never write |
| `FA` | Lighting color (G95NC) | `rw` | —; never write |
| `FE` | Unknown (FALCON) | `unknown` | Read max/current `02`/`02`; the legacy reset meaning does not apply; never write |

Unclassified `SAM` fallback (no platform match): `01`, `02`, `03`, `0B` unidentified controls (`unknown`); `07` six-axis reset (`wo`); `60` model-dependent input (`rw`); `B0` possible settings store (`wo`); `C6` possible six-axis reset (`unknown`); `DB`/`DC` model-dependent (`DB` `unknown`, `DC` `rw`); `E7`, `EB`, `EE`, `FD` unidentified (`unknown`); `C6`, `E7`, `EB`, `EE`, `FD` direct-read blocked; never write.

## Model selection

Product codes are decimal (4-hex-digit form in parentheses). All registers in model layers: never write.

| Model / layer | Match | Registers / differences |
|---|---|---|
| SyncMaster 244T | `SAM` `486` (`01E6`); `samsung.syncmaster` | `E0`: `00` Warm2, `01` Warm1, `02` Normal, `03` Cool1, `04` Cool2, `05` Cool3, `06` Cool4. `F2`: `00` -0.2, `01` -0.1, `02` 0, `03-08` +0.1 to +0.6 |
| SyncMaster 245T | `SAM` `757` (`02F5`); `samsung.syncmaster` | `DC`: `01` Text, `02` Internet, `03` Game, `04` Sport, `05` Entertain, `06` Custom, `F0` Dynamic Contrast. `E0`, `F2` as 244T |
| SyncMaster E1920 | `SAM` `1699` (`06A3`); `samsung.syncmaster` | `DB`: `00` Auto, `04` Wide. `DC` list B. `E0` generic list. `EC`: `00` Off, `01` Lean back 1, `02` Lean back 2, `03` Standing, `04` Side, `05` Custom. `F2`: `00-02` Mode 1-3. `F7`: `00` Off, `01` Low, `02` Middle, `03` High |
| SyncMaster S22A100N | `SAM` `2152` (`0868`); `samsung.syncmaster` | `14` override: `03` Warm2, `04` Warm1, `07` Cool1, `08` Cool2, `0B` Normal |
| S24F354FHU | `SAM` `3360` (`0D20`); `samsung.syncmaster` | `14`: `02` Normal, `03` Warm2, `04` Warm1, `07` Cool1, `08` Cool2, `0B` Custom. `DC`: `01` Standard, `02` Cinema, `06` Custom, `F0` Dynamic Contrast. `F2`: `00-02` Mode 1-3. `F3`: `00-02` Standard/Faster/Fastest. `F7`: `00` Off, `02` Low, `03` High, `04` Auto |
| LS27R350 | `SAM` `4179` (`1053`); `samsung.legacy` | `14` override (MCCS presets): `01` sRGB, `05` 6500 K, `06` 7500 K, `08` 9300 K, `0B` User 1 |
| C27HG70 | `SAM` `3606` (`0E16`); `samsung.legacy`, `samsung.falcon`, `samsung.syncmaster` | `60`: `05` HDMI1, `06` HDMI2, `09` DP |
| C49RG9x | `SAM` `3996` (`0F9C`); `samsung.legacy` | `60`: `03` DP2, `06` HDMI, `09` DP1. `F3`: `00` Standard, `01` Faster, `02` Fastest |
| Odyssey G5 (SAM7119) | `SAM` `28953` (`7119`); `samsung.legacy`, `samsung.falcon`, `samsung.syncmaster` | `60`: `05` HDMI1, `06` HDMI2, `09` DP. Table is specific to `SAM7119`; other G5 units differ |
| Odyssey G7 (LC32G7xT) | `SAM` `28762` (`705A`); `samsung.legacy`, `samsung.falcon`, `samsung.syncmaster` | `60`: `05` HDMI1, `06` HDMI2, `09` DP1. `87`: raw `00-19` = 0-100% sharpness in steps of 4 |
| Odyssey Neo G9 G95NC | `SAM` `29814` (`7476`); `samsung.falcon` | `DB`, `F8`, `F9`, `FA` as in the Legacy/FALCON table |
| LEMON23V2 | Capability token `LEMON23V2`; extends `samsung.lemon` | `2D`: `E4=01` (AV) `00` Dynamic, `01` Standard, `02` Movie; any other successful `E4` value = PC list `00` Custom, `01` Cinema, `02` Dynamic Contrast. `E4`: only `0001` = AV, otherwise PC |
| LEMON23V3 | Capability token `LEMON23V3`; extends `samsung.lemon` | `ED` `SH=00` readback swaps red/blue: `01`/`02` and `04`/`05` exchanged. `SH=01` fields unresolved |

## Quirks and safety

- Platform determines meaning: the same address means different things on LEMON, SyncMaster, and FALCON (e.g. `E0`, `E1`, `E2`, `E8`, `EB`, `F0`, `F2`, `F8`, `F9`, `FE`). Never carry a meaning across platforms.
- SyncMaster definitions require advertisement; `01-04`, `07` additionally require `02`+`03` advertised; `08-0B` require `08` and (`09` or `0A`) advertised.
- Direct-read blocked: `C6`, `E7`, `EB`, `EE`, `FD` (unclassified fallback), `E7`/`FD`/`04` (LEMON). Plain reads elsewhere return no usable data for: LEMON `04`, SyncMaster `07`, `B0`, `FE`.
- Never write: all registers marked above; in particular SyncMaster `01-04`, `07-0B`, `FE` and private `C6`/`C7` commands (they collide with MCCS degauss / restore-factory / restore-colour addresses), LEMON `04` (`F1` = reset all), `E0`, `E7`, `EB` selector writes, `FD`, and every FALCON `unknown` register.
- Non-LEMON `60`: advertised values are unreliable and readback may differ from the write value; use only the exact model/product-code table. LEMON `60`: use advertised values only.
- `DB=FD` on SyncMaster selects the extended image size in `EB`; `14` and `E0` are alternative colour-preset locations (per model).
- LEMON `2D` and `ED` layouts need a successful `E4` / `SH` read first; `E2`/`E3`/`F8` read layouts differ from their write commands.
- FALCON `unknown` registers (`2D`, `2F`, `E0`, `E5-E7`, `E9`, `F7`, `FE`): no confirmed function or value names; treat as never write, do not apply LEMON or SyncMaster meanings.
- Standard `10` (brightness) keeps the MCCS address on legacy/FALCON models but is unreliable there: reads may return `0` or picture-mode values and writes may fail; a power-on write is unsafe on some models. Read first; never write without approval.
- Pre-LEMON CRG9/G9/Neo G9: DDC/CI on HDMI only, not on DisplayPort; Odyssey G6: no DDC/CI.
- C49RG9x and Odyssey G7: `60` values as tabled, but DP1-to-DP2 switching via `60` does not work; DDC/CI is on HDMI only for C49RG9x.
