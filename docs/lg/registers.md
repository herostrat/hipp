# LG

## Identification

- EDID manufacturer ID: `GSM`.
- Applies to LG monitors (UltraGear, UltraWide, UltraFine, Ergo and others). `LGD` is the panel maker and does not identify an LG monitor.
- Model name: VCP `AF`; extended monitor ID: VCP `A1`.
- Capability markers: picture-mode masks `4D`/`4E`/`4F`/`45`, color-preset mask `6A`, gamma mask `7A`, aspect mask `F4`, PIP/PBP state `D7`.
- Some UltraFine models for Mac are controlled over USB instead of DDC/CI.

## Registers

### Picture and color

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| 15 | Picture Mode | rw | Mode index; only modes whose bit is set in 4D/4E/4F/45. 1 Reader, 2 DICOM (Clinical), 3 DICOM (Diagnostic), 4 HGIG, 5 unlabelled, 6 Color Weakness, 7 Red Weakness, 8 Green Weakness, 9–10 Dark Room 1/2, 11 Custom, 12 DICOM (Custom), 13 RTS Game, 14 Custom Game, 15 sRGB, 16–17 Reader1/2, 18–19 Calibration1/2, 20 DICOM, 21 DCI, 22 EBU, 23 Rec.709, 24 SMPTE-C, 25 DCI-P3, 26 Adobe RGB, 27 Calibration, 28–29 FPS Game 1/2, 30 FPS, 31 RTS, 32 Photo, 33 Text, 34–35 Vivid1/2, 36 Standard, 37 Cinema (AV), 38 Custom (AV), 39 HDR Effect, 40 HDR Vivid, 41 HDR Standard, 42 HDR Game, 43 HDR Cinema, 44 Mono, 45–46 Gamer 1/2, 47 Pathology, 48 Cinema, 49 Vivid, 50 Rec.2020, 51 HDR P3-D65 PQ, 52 HDR BT.2100 PQ, 53 HDR BT.2100 HLG, 54 BT.709, 55 BT.2020, 56 P3-D65, 57 P3-D65 PQ, 58 BT.2100 PQ, 59 BT.2100 HLG, 64 Game, 65 Personalized Picture |
| 45 | Picture Mode Mask 48–63 | ro | Bit n set = mode 48+n available |
| 4D | Picture Mode Mask 0–15 | ro | Bit n set = mode n available |
| 4E | Picture Mode Mask 16–31 | ro | Bit n set = mode 16+n available |
| 4F | Picture Mode Mask 32–47 | ro | Bit n set = mode 32+n available |
| 14 | Color Preset | rw | 3 Warm, 5 Medium, 9 Cool, 11 Custom, 13 6500K, 15 7500K, 19 9300K; only presets whose bit is set in 6A. 38GL950G swaps Warm=5 / Medium=3. Manual slots use internal IDs 65500–65502, not VCP 14 values. |
| 6A | Color Preset Mask | ro | Bits 0–6: Warm, Medium, Cool, Custom, 6500K, 7500K, 9300K; bits 7–9: Manual 1/2/3 |
| 69 | Manual Color Temperature | rw | Kelvin, sent unchanged; only while a Manual preset is active. Manual 1: 5000–10000 K (500 K ticks to 9000, then 9300, 10000). Manual 2/3: 4000–10000 K (4000, 4400–8900 in 300 K steps, 9300, 10000). |
| 72 | Gamma | rw | 5120 Off, 10240 Gamma 0, 15360 Gamma 1, 20480 Gamma 2, 25600 Mode 1, 30720 Mode 2, 35840 Mode 3, 40960 Mode 4, 100 1.8, 101 2.0, 102 2.2, 103 2.4, 104 2.6, 105 DICOM; only items listed by 7A |
| 7A | Gamma Preset Mask | ro | Advertises supported 72 items |
| F4 | Aspect Ratio Mask | ro | Bits 0–4 map to F5 values 0–4; bit 5 maps to 0xF1 (no label, never offered) |
| F5 | Aspect Ratio | rw | 0 1:1, 1 Wide, 2 Original, 3 Cinema1, 4 Cinema2; 0xF1 (241) excluded |
| F6 | Smart Energy Saving | rw | 0 Off, 1 Low, 2 High |

### Identity and status

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| A1 | Extended Monitor ID | ro | Vendor value; do not publish |
| AF | Monitor Model Name | ro | Text |
| D7 | PIP/PBP Status | status | 1 or 255 = Off; any other value = PIP/PBP active except 1001 (read failure). Host-side screen layouts are not wire values. |
| E2 | HDR Status | status | Values 1/2 reported; 2 likely HDR active. Direct read blocked on G-Sync models. HDR is selected through picture modes (15); there is no HDR setter. |
| E3 | Smart Dual Monitor / ULMB | rw | ULMB only on 25GR75FG; direct read blocked; G-Sync models need E0/E1 setup writes |
| E4 | Calibration / Response Time | rw | GSYNCR4: response time; direct read blocked. Other models: calibration register. Never write except response time on GSYNCR4. |

### Access-gated and calibration registers

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| E0 | Eye Fine Window / G-Sync Access Sequence | unknown | Setup writes before reading E2/E3/E4 on G-Sync models: E0=0x4E56 (`NV`), E1=0x5652 (`VR`); the HDR read writes E0=E1=E2=0. A read-only tool cannot read those registers without writes. |
| E1 | Dual Web Mode | unknown | Companion register to E0 |
| E5–EB | Calibration / LUT / Pattern | unknown | E5 read gamma, E6 write gamma LUT, E7 write color matrix, E8 scaler block enable, E9 scaler pattern enable, EA internal pattern, EB new color matrix. Never write. |
| EC | Smart Resolution | rw | Vendor setting; meaning unknown |
| ED | PIP/PBP Mode (enum only) | unknown | Not read or written |
| EE | Screen Split OSD Menu | unknown | Vendor setting |
| EF | Display ID / Variant-Specific FreeSync | unknown | Model-dependent |
| FB | Scaler Firmware ISP Area | unknown | Never write |

### F-Engine and other controls

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| F0 | Heartbeat | wo | Write 0x00FF; not called by the host |
| F1–F3 | F-Engine Brightness / ACE / RCM | unknown | Vendor picture processing |
| F7 | Response Time | rw | 0 Off, 1 Faster, 2 Fast, 3 Normal; 25GR75FG uses 0x00 Off, 0x80 Faster, 0x40 Fast, 0x20 Normal; GSYNCR4 uses E4 |
| F8 | FreeSync | rw | 0 Off, 1 On, 2 Basic, 3 Extended; disruptive |
| F9 | Black Stabilizer | rw | 1–100; GSYNCR4 uses opcode 2E instead |
| 2E | Black Stabilizer | rw | GSYNCR4 only; replaces F9; 1–100 |
| FA | Motion Blur Reduction | rw | 1 On, 2 Off |
| FC | F-Engine Mode Select | rw | Vendor setting |
| FD | Power Lamp Indicator / Focus View | rw | Focus View models write 0x0000 or 0x0100, up to 3 retries 150 ms apart; polarity unresolved |
| FE | Image Gamma Preset (enum only) | unknown | Not used |

## Model selection

Single vendor layer for all `GSM` displays. Two model layers override it: `38GL950G` swaps Warm/Medium on `14`, and `25GR75FG` replaces the `F7` response-time table. Family variants are selected by capabilities and model type, not by EDID ID alone: GSYNCR4 (E4 response time, 2E black stabilizer), GSYNC2_PROFILE (38GL950G color swap), FOCUSVIEW (FD), and 25GR75FG (ULMB, F7 bitmask).

## Quirks and safety

- E2/E3/E4 are direct-read blocked on G-Sync models; reading them requires the E0/E1 setup writes.
- E4–EB are calibration/LUT/pattern registers: never write. E4 is writable only as response time on GSYNCR4.
- Writes to 15, 14 and 72 are gated by the 4D/4E/4F/45, 6A and 7A masks. 69 is valid only in a Manual preset.
- 38GL950G swaps Warm and Medium on 14; all other models use Warm=3, Medium=5.
- Response time is F7, except GSYNCR4 (E4). Black stabilizer is F9, except GSYNCR4 (separate opcode `2E`).
- F4 bit 5 advertises ratio 0xF1, which has no label and is never offered.
- D7: 1/255 = no PIP/PBP; 1001 = read failure; any other value means active. The host layout enum is not a wire value.
- HDR has no setter; use picture mode 15 (HDR Effect, HDR Vivid, BT.2100 PQ/HLG and similar).
- Manual color-temperature slots are selected by internal IDs 65500–65502, not by VCP 14 values.
