# Samsung legacy host protocol

Non-MCCS protocol details for Samsung models without the `LEMON` capability token.

## Platform selection

| Platform tag | Identification | Register family |
|---|---|---|
| none / `PLUM` / `550` | Business LCD era; no `SAMSUNGCMDS`, `FALCON`, `LS27R35` | SyncMaster |
| `SAMSUNGcmds(...)` malformed, no `model()` | Capabilities contain text `SAMSUNGcmds`; advertised `60` values unreliable | Legacy |
| `FALCON` | `model(FALCON)`; Novatek scaler firmware, also seen on other brands | Legacy / FALCON |
| `LS27R35` | `model(LS27R35)` | Legacy |
| `LEMON<yy>V<n>` | 2023+ platform with `LEMON` token and advertised `60` | LEMON |

Pre-2023 CRG9/G9/Neo G9 carry DDC/CI on HDMI only, not DisplayPort; Odyssey G6 has no DDC/CI. On C49RG9x and Odyssey G7, switching DP1 ↔ DP2 via VCP `60` does not work.

## Private DDC/CI command page C6/C7

- Private write frame: command byte `C6` with sub-code and value; private reads use `C7` or `C0`.
- On dxva2 the host wrapper drops the private command byte and calls Set VCP with the sub-code as the VCP code. Sub-codes are low MCCS codes `01`–`04` and `07`–`0B` advertised in `vcp()`.
- On models that advertise those codes, they carry Samsung meanings instead of MCCS: `01` PIP, `02` PIP source, `03` PIP size, `04` PIP position, `07` six-axis colour reset, `08` Color Weakness mode, `09`/`0A`/`0B` Color Weakness channel levels.
- Never send MCCS restore-default or degauss commands (`01`–`04`, `08`) to a legacy Samsung that lists these codes in `vcp()`.

## OSD-lock session

- `F5`: `1` locks the OSD while the host tool runs, `0` unlocks on exit. `B0 = 1` saves settings before unlock.
- `F5` read value `2` means the monitor requests the guided setup wizard. First-start protocol probe: write `F5 = 3`, wait 200 ms, read `F5`, then write `F5 = 2`; expected readback values include `0x13`, `0x15`, `0x17`, `0x19`, `0x1B`.
- `E9` button lock is written together with `F5`: locking writes `E9 = 1`; exit writes `F5 = 0`, restores `F0`, and writes `E9 = 0`. Each write is read back after a short wait, up to five attempts.
- `F8` substitutes for MCCS `AA` (screen orientation) on the `E0` colour-tone family; stores the source value as `F8` or `AA`.

## MagicZone controls

| Code | Control |
|---|---|
| `F9` | Brightness |
| `FA` | Hue |
| `FB` | Saturation |
| `FC` | Sharpness |
| `FE` | Reset (`1`), then re-read `F9`–`FC` initial values |

Initial and maximum values are host-side per-model data; `LEMON` models reuse `F8`/`F9` for lighting.
