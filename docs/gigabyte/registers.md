# Gigabyte / AORUS

## Identification

- EDID manufacturer ID `GBT`; Gigabyte and AORUS share the same ID space.
- Display name vs EDID product code: a monitor is identified by its EDID product code (`GBTxxxx`, e.g. `GBT2404` = product code `0x2404`); the model name comes from the product-code table. Branding is not in the ID: `AOR_GBT_Flag` selects the AORUS or Gigabyte picture-mode table.
- Three register layouts exist: USB-bridge sub-code (`E0` plus a sub-code byte), direct VCP (`E1`–`FE` over the video cable, only for `hdmi_flag` 1) and paged (`F8` selects page 0/1/2).
- USB bridge devices: VIA Labs `2109:8883`, `2109:8884`, `2109:8886`; Realtek `0BDA:1100`; Genesys `05E3:0F01`.
- Per product code the model table stores `hdmi_flag`, `AOR_GBT_Flag`, KVM, `DDC_TYPE`, hotkey index, picture-mode type and quick-switch type.

## Registers

Addresses are hex.

### USB bridge (E0 sub-code)

Set: `51 85 03 E0 <sub> <hi> <lo> <chk>`; get: `51 83 01 E0 <sub> <chk>`. A plain one-byte Set VCP cannot express the sub-code. Standard `10`, `12`, `62`, `87` are plain MCCS on the same path.

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| E0 | Extended command selector | selector | sub-code byte selects the `E0/xx` functions below; USB-bridge path only; direct read blocked; never write without the sub-code meaning |
| E0/02 | Black Equalizer | rw | 0–20 (CV27Q 0–15) |
| E0/03 | Color temperature | rw | 0 cool, 1 normal, 2 warm; 4-preset models 0 cool, 1 natural, 2 normal, 3 warm |
| E0/04–06 | User Red / Green / Blue | rw | raw |
| E0/07 | Gamma | rw | 1–5 = 1.8, 2.0, 2.2, 2.4, 2.6 (UI labels vary) |
| E0/08 | Color Vibrance | rw | 0–20 |
| E0/09 | Overdrive | rw | 0 off, 1 smart OD, 2 picture quality, 3 balanced, 4 speed; model profiles override |
| E0/0A | Aim Stabilizer (DyAc) | rw | 0 off, 1 on |
| E0/0B | Low Blue Light | rw | 0–10 |
| E0/0C | FreeSync / Adaptive Sync | rw | 0 off, 1 on; the panel may blank |
| E0/0D | Super Resolution | rw | 0–4 |
| E0/0E–11, 13–15 | PIP/PBP | rw | 0E mode 0 off/1 PIP/2 PBP; 0F source; 10 display switch; 11 audio switch (legacy); 13 audio switch; 14 size 0 large/1 medium/2 small; 15 location 0 LT/1 RT/2 LB/3 RB |
| E0/18–23, 25–2B | Dashboard, timer, counter | mixed | 18 on/off, 19 location 0 up/1 down; 1A–21 sensor pushes (wo): CPU temp/freq/fan/usage, GPU temp/freq/fan/usage; 22 refresh display 0/1; 23 timer direction 0 off/1 up/2 down; 25 timer value (ro); 26 timer set (wo); 27 pause/continue; 28 counter on/off; 29 counter read (ro); 2A counter write (wo); 2B info location (0–2 left, 0x100–0x102 right) |
| E0/2C | Picture mode | rw | see Model selection |
| E0/2D | Input source | rw | 0 HDMI 1, 1 HDMI 2, 2 DisplayPort, 3 USB-C, 4 DisplayPort 2, 5 Mini DP |
| E0/2E–31 | Audio input, OSD, LED | rw | 2E 0 HDMI/DP, 1 USB codec, 2 auto (AD27QD, KD25F); 2F transparency 0–4 = 0/20/40/60/80 %; 30 display time 0–5 = 5–30 s; 31 LED 0 on, 1 off, 2 standby on |
| E0/32–35 | Quick switch up / down / right / left | rw | raw joystick assignment |
| E0/36–37 | Custom crosshair upload / Crosshair | wo / rw | 36 USB bridge only; 37 0 off, 1–4 type |
| E0/38–3F | Firmware, Eagle Eye, OSD size, Flash Bang | mixed | 38 firmware version (ro); 39 Eagle Eye 0/1; 3A OSD size 1x/2x; 3B Flash Bang 0 off/1 setup 1/2 setup 2; 3C–3F parameters and game time |
| E0/40–49 | Dashboard titles, Night Vision | rw | 40 mouse DPI, 41–48 CPU/GPU temp/freq/fan/usage titles 0/1; 49 Night Vision 0/1 |
| E0/4A, 4C, 50–54 | Sensor push, reset, status | mixed | 4A DPI push (wo); 4C picture reset (wo, 1); 50/51 status (ro); 52 Stop ISP (wo, 1); 53 HDR status (ro); 54 Stop DDC (wo, 0x10) |
| E0/55–5D | Sensor N/A placeholders | wo | 1 = N/A |
| E0/5F–63 | OSD joystick centre/up/down/right/left | wo | 1 = press |
| E0/64–65 | SoC number / picture single reset | rw / wo | 64 also used by firmware flash; 65 destructive |
| E0/69–6C | KVM | mixed | 69 B/C 0 B, 1 C; 6A enable (ro); 6B B input; 6C C input (input codes as 2D); on the Genesys path 6C writes go to 6B |
| E0/6E–72 | Local dimming, overclock, light/color/dark enhance | rw | raw; overclock shares F1 bits |
| E0/73–7E | 6-axis saturation/hue | rw | R, G, B, C, M, Y pairs (saturation, hue) |
| E0/7F–83 | Panel time, pixel clean, AOCS | mixed | 7F panel using time (ro, never write); 80 pixel clean 0 off/1 on/2 execute; 81 pixel clean count/time (ro, never write); 82 AOCS enable 2 execute; 83 AOCS time (ro) |
| E0/84–87 | Rotate, ANC, ANC level, mic position | mixed | 84 0 landscape, 1 portrait; 85 ANC 0/1; 86 0 very high … 4 very low; 87 mic position (not MCCS 87) |

### Direct VCP

Available only with `hdmi_flag` 1. `DDC_TYPE` changes the meaning of several codes.

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| E1 | DDC version | ro | 0/1/2; 2 keeps `DDC_TYPE` 2 |
| E2 | Aim Stabilizer | rw | 0 off, 1 on |
| E3 | Black Equalizer | rw | 0–20 |
| E4 | Super Resolution | rw | 0–4 |
| E5 | Overdrive | rw | default 0 off, 1 smart OD, 2 picture quality, 3 balanced, 4 speed; model table overrides |
| E6 | FreeSync / Adaptive Sync | rw | 0 off, 1 on on `DDC_TYPE` 0, 3, 4, 6 |
| E7 | Picture mode | rw | see Model selection; write only with a model entry |
| E8 / E9 / EA | Color Vibrance / Gamma / Color Temperature | rw | E8 0–20; E9 1–5 = 1.8–2.6; EA 0 cool, 1 normal, 2 warm |
| EB | User Red / Refresh rate display | rw | User Red all types; refresh display 0 off/1 on on `DDC_TYPE` 1, 2 |
| EC | User Green | rw | raw |
| ED | User Blue / FreeSync / Counter on/off | rw | User Blue all types; FreeSync 0/1 on `DDC_TYPE` 1, 2, 5; counter 0/1 all types |
| EE | Low Blue Light / Counter value (read/write) | rw | Low Blue Light 0–10 |
| EF | Crosshair / Picture reset | rw | Crosshair 0 off, 1–4 on `DDC_TYPE` 1, 2; reset 1 all types |
| F0 | Input source | rw | 0 HDMI 1, 1 HDMI 2, 2 DP, 3 USB-C, 4 DP 2, 5 Mini DP |
| F1 | Eagle Eye / Night Vision / Overclock | rw | Eagle Eye 0/1; Night Vision 0/1; overclock raw |
| F2 / F3 | OSD display time / OSD transparency | rw | 0–5 = 5–30 s; 0–4 = 0/20/40/60/80 % |
| F4–F7 | Quick switch up / down / left / right | rw | raw |
| F8 | LED indicator | rw | 0 on, 1 off, 2 standby on |
| F9 | Gaming timer direction / Firmware version | rw | timer 0 off, 1 up, 2 down; firmware version on read |
| FA | Gaming timer pause/continue | rw | 0 pause, 1 continue |
| FB | Gaming timer value / set / Local dimming | rw | shared meaning |
| FC | Refresh rate display | rw | 0 off, 1 on on `DDC_TYPE` 0, 3, 4, 5, 6 |
| FD | Info location | rw | 0 LT, 1 LC, 2 LB, 0x100 RT, 0x101 RC, 0x102 RB |
| FE | Crosshair | rw | 0 off, 1–4 type on `DDC_TYPE` 0, 3, 4, 5, 6 |

`DDC_TYPE`-dependent summary: FreeSync `E6` (types 0,3,4,6) or `ED` (1,2,5); refresh display `FC` (0,3,4,5,6) or `EB` (1,2); crosshair `FE` (0,3,4,5,6) or `EF` (1,2).

### Paged layout

`F8` selects the page (200 ms wait); every paged read is a write and page 0 is restored afterwards. Applies to AORUS ELITE FO27Q28G, FO27Q24G, FO32U24G, FO27Q54G.

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| F8 | Page select | selector | 0 page 0, 1 page 1, 2 page 2 |
| E1 | DDC version / crosshair colour adapt, Night Vision v2 | selector | page 0 read only; page 2 0 off, 1 on |
| E2 | Aim Stabilizer / HUD switch | selector | page 0 and page 1; 0 off, 1 on where listed |
| E3 / E4 | Black Equalizer / Super Resolution; HUD capture | selector | page 0 read/write; page 1 capture H/V start (wo) |
| E5 | Overdrive / H size | selector | page 0 read/write; page 1 H size (wo) |
| E7 / E8 / E9 | Picture mode / Color Vibrance / Gamma; HUD window | selector | page 0 read/write; page 1 V size, display H/V start (wo) |
| EA / EB | Color Temperature / Refresh display; overlay, map reset | selector | page 1 overlay transparency, map reset (wo) |
| ED / EE | FreeSync / Low Blue Light; AI sensor, adaptive light | selector | 0 off, 1 on where listed |
| EF | Crosshair | selector | page 0 |
| F0 / F1 | Input / Eagle Eye (DDC v1/v2); adaptive light, privacy alert | selector | page 1 has adaptive light adjust and privacy alert |
| F2 / F3 | OSD time / transparency; eye-care reminder, OLED auto awake | selector | page 1 0/1 where listed |
| F4 / F5 / F6 / F7 | Quick switch up/down/left/right; OLED care | selector | page 1 awake adjust, status (ro), pixel clean start, static control |
| F9 / FA / FB | Timer direction / pause / timer; OLED pixel shift, APL, sub-logo | selector | page 2 FB Eagle Eye (DDC v3) |
| FD | Info location; OLED corner dim; privacy alert | selector | page 0 location codes; page 1 0/1; page 2 privacy alert (DDC v3) |

## Model selection

- EDID `GBT` plus product code selects the model and its flags; the table has 132 entries and `_1`/`_2` names are firmware variants. Examples: `GBT2404` GS25F2 (`DDC_TYPE` 5), `GBT2724` GS27QA (`DDC_TYPE` 6, forced to 2), `GBT3200` G32QC (`DDC_TYPE` 0).
- `hdmi_flag` 1 enables direct VCP; `hdmi_flag` 0 models use the USB bridge only (for example many FI/FV, M27/M28/M32/M34 and G24F/G27F/G27Q/G32QC models).
- `DDC_TYPE` is 0, 1, 2, 5 or 6. Type 2 falls back to type 0 unless `E1` reads 2; product code `GBT2724` is forced to type 2.
- `AOR_GBT_Flag` 1: 0 Standard, 1 FPS, 2 RTS/RPG, 3 Movie, 4 Reader, 5 sRGB, 6–8 Custom 1–3. Flag 0: 0 Standard, 1 AORUS, 2 FPS, 3 RTS/RPG, 4 Movie, 5 Reader, 6 sRGB, 7–9 Custom 1–3.
- Overdrive `E5` variants by extended high nibble: `0x00` five-step (most G/M/GS, FO48U, FV43U, FI32Q/U); `0x10`/`0x50` off/on (GS27F/Q/FC/QC, GS32Q/QC, GS34WQC, OLED models); `0x20` picture quality/balanced/speed (FI25F, G32QC, FI27Q, AD27QD, KD25F, CV27Q, FI27Q-X, CV27F); `0x30` adds auto (M27F); `0x40` adds smart OD (G32QC A); `0x60` off/smart OD (GS27QA). G27Q/G27F use the five-step table because the first matching entry wins.
- Direct FPS setter writes `E7 = 3` (Movie), while the USB path writes 1; verify which value selects FPS on the model.

## Quirks and safety

- `E0` needs raw I2C to `0x37` (or the bridge): no standard `Set VCP` can carry the sub-code. Realtek checksum = XOR from `0x51`, address `0x6E` omitted.
- `DDC_TYPE` changes the meaning of `E6`, `EB`, `ED`, `EF`, `FC`, `FE`; `EB`, `ED`, `EE`, `EF`, `F1`, `F9`, `FB` are each shared by two or three functions. Never write them without the model entry.
- Never write `E0/7F` (panel using time), `E0/81` (pixel clean count), `E0/4C` and `E0/65` (picture resets), `E0/52` (Stop ISP), `E0/54` (Stop DDC), or firmware-flash sub-codes.
- `F1` masks clear unrelated bits: Eagle Eye off uses `& 0x11111110`, Night Vision off `& 0x11111011`, so overclock can lose its value.
- `E0/6C` KVM C writes go to `6B` on the Genesys path. VRR toggling (`E6`, `ED`, `E0/0C`) may blank the panel.
- Paged data registers are only valid after `F8`; `F8` is LED indicator in the non-paged layout. Page 1/2 writes include OLED and HUD controls: never write the capture/map-reset/OLED items without approval.
- Dashboard sensor pushes (`E0/1A`–`21`, `4A`, `26`) are multi-byte; newer firmware refuses raw sends for sub-codes 0x1A–0x21 and 0x4A.
