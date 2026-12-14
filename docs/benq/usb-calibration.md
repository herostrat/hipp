# BenQ USB hardware-calibration reference

Hardware calibration does not use the video cable. The host sends standard DDC/CI frames over a
USB link to the monitor: either an FTDI FT232H in MPSSE I2C mode or a BenQ HID bridge `04A5:A005`.
Inside those frames, MCCS codes `FD`, `FE` and `FF` are BenQ command pages carrying a command byte,
a subcommand and data. LUT data is written in chunks of `Lut3DPgSize` bytes; Realtek matrix uploads have no EEPROM command, MStar matrix uploads end with a save command.

## USB transports

### FTDI FT232H (MPSSE to I2C)

- Devices are enumerated with `FT_CreateDeviceInfoList` / `FT_GetDeviceInfoList`, filtered to type 8
  (FT232H) and opened by location ID (`FT_OpenEx(..., FT_OPEN_BY_LOCATION)`); no VID/PID check.
  FTDI ports are listed before HID ports.
- Init (MPSSE): `FT_ResetDevice`, `FT_SetChars`, 5000 ms timeouts, latency,
  `FT_SetBitMode(0,0)` then `FT_SetBitMode(0,2)` (MPSSE), 50 ms wait; sync test `84 AA` expects
  `FA AA`, then `85`; `8A 97 8D` (60 MHz, no adaptive clocking, 3-phase clocking); `80 03 03 82 …`
  (pin directions/values); clock divisor `86 B7 0B` (0x0BB7 gives 10 kHz, about 6.7 kHz with
  3-phase clocking).
- I2C start/stop and byte transfers are MPSSE sequences (`80 FD FB`, `80 FC FB`, `80 FF FB`,
  `11`/`13`, `20 00 00`, `87`).
- Frames are DDC/CI to 7-bit slave `0x37`; after each write the host waits 300 ms (in 300 ms steps,
  interruptible).

### HID bridge `04A5:A005`

Enumerated with `hid_enumerate(0x04A5, 0xA005)` and opened by VID, PID and serial. Default device
data: `A5 04 05 A0 | 01 02 77 EF | 17 16 15 1E | 10 0B 0C 00`. Each transfer is a 64-byte output
report followed by a 30 ms wait, with up to 30 attempts.

| Byte | Write | Read request |
|---|---|---|
| 0 | `02` report ID | `02` |
| 1 | `77` | `77` |
| 2 | `0C` I2C write | `0B` I2C read |
| 3 | frame length without `6E`, minus 1 | `32` (50 bytes) |
| 4 | `00` | `00` |
| 5–8 | `37 00 51 00` (slave, source `0x51`) | `37 00 51 00` |
| 9… | `(0x80\|n) <payload> <checksum>` | – |
| 0x3C | sequence counter, +1 per report | counter |
| 0x3D–0x3E | 16-bit sum of bytes 0–0x3C, low byte first | sum |
| 0x3F | `EF` | `EF` |

## DDC/CI framing

- Write frame: `6E 51 (0x80|n) <payload n bytes> <checksum>`, checksum = XOR over every byte from
  `6E`. `0x6E` is the 7-bit slave `0x37` shifted left; `0x51` is the host source address.
- Payload byte 0 is `01` (Get) or `03` (Set), as in MCCS Get/Set VCP Feature.
- Payload byte 1 is the page: `FE` settings, `FF` device and calibration info, `FD` PMU flags, or a
  plain MCCS code for generic functions.

## Replies and acknowledgement

- `6E 80 BE` (DDC/CI null message) is an ACK; otherwise the last data byte is the value.
- A VCP-style reply is `6E (0x80|n) …` with `reply[4] == request[1]` (page echo); data starts at
  byte 7 and is `n − 5` bytes long.
- The HID bridge additionally checks reply code `1E`, echo `0B`, the sequence counter and the
  16-bit sum in the input report.
- API error codes: `0xE01` open failed, `0xE02` no device, `0xE04` failed after 5 attempts,
  `0xEFF` cancelled, `0xEFE` allocation.

## Command pages

Get commands are `01 <page> …`, set commands `03 <page> …`; `xx` is a parameter byte. Direction and subcommand details are given where a command differs between get and set.

| Area | Commands |
|---|---|
| Plain MCCS | `01 <vcp>` / `03 <vcp> <hi> <lo>`; `01 C0` usage time; `01 D2` / `03 D2 …` asset tag |
| Colour temperature (`FE 01`) | `00` preset, `01` RGB gain, `02` RGB gain EEPROM, `03` max |
| Gamma / gamut / mode | `FE 02` gamma, `FE 1B` gamut, `FE 0E` preset mode, `FE 0F` native mode, `FE 10` channel, `FE 0A` input list/index |
| Calibration mode (`FE 07`) | `00` index, `01` PWM, `02` RGB gain, `04` post-gamma LUT, `05` 3x3 matrix, `06` save to EEPROM, `07` pre-gamma LUT, `09` 3D LUT data, `0A` uniformity table, `11` 3D LUT info (Get) / scale set, `14` pre-gain, `15` SDR/HDR path; `FE 0C 00` sensor parameter; `FE 13 04`–`07` load linear tables (write-only); `FE 18` HDR auto switch (write-only) |
| Bypass / linear (`FE 13`) | `00`–`03` bypass pre-gamma, post-gamma, 3D LUT, gamut matrix; `04`–`07` load linear tables (write-only) |
| 6-axis (`FE 09`) | `04`/`05` hue, hue max; `06`/`07` saturation, saturation max |
| Uniformity | `FE 0D 00` on/off; info `FF 10 00` / `01` / `02` |
| OSD / HDR | `FE 11 00` OSD lock, `FE 18 00` HDR auto switch, `FE 1A 00` backlight during auto-calibration |
| Test pattern (`FE 19`) | `00` on/off, `01` RGB 16-bit per channel, `02` size, `03` position |
| Device info (`FF`) | `01` name, `02` serial, `03` production date, `04` firmware, `05` scaler ID, `06` maintenance date, `07` backlight steps, `09 00` LUT info, `09 01`/`02` gamma list, `0A` gamut list, `0B` colour temperatures, `0C` preset modes, `0E` native resolution, `0F` calibration slots and name strings, `13` calibration type, `15` settings, `18 00` scaler MCU status |
| Embedded calibrator (`FF 17`) | `00` motor, `01` status, `02` firmware, `03` serial, `04` manufacture date, `05` correction date, `06` correction matrix, `07` XYZ measurement, `08` run auto-calibration, `09` final status, `0A` refresh |
| PMU flags (`FD 02`) | `00` status, `01 xx` name (read/write) |
| Device info extras | `FF 0B`/`FF 0C` require count/list forms; `FF 0F 00/01/03/04/05/06` name strings; asset tag magic prefix `50 58`; `03 D2` writes; `01 FF xx` version |

## LUT info and scaler selection

`GetLUTInfo` (`01 FF 09 00`) returns a block: `[0]` PreGammaQty, `[1]` PreGammaDepth, `[2..3]`
PreGammaEntry (big-endian), `[4]` PreGammaPgSize, `[5]` PreGammaLutType, `[6..11]` the same for
post-gamma, `[12]` Lut3DQty, `[13]` Lut3DDepth, `[14]` Lut3DMatrix, `[15..16]` Lut3DEntry
(big-endian), `[17]` Lut3DPgSize, `[18]` Lut3DType. Only `Lut3DEntry` (N) and `Lut3DPgSize` (P)
drive the 3D LUT upload; the 1D gamma formats have fixed sizes.

`GetDisplayScalarID` (`01 FF 05`) returns a string: containing `MST` means MStar (type 1),
containing `RTD` means Realtek (type 0), otherwise type 2. Timings follow the same split (for
example a 2000 ms post-write wait on Realtek, `0x28`/`0x32` steps on MStar).

## Calibration upload formats

### Common rules

- Payloads are `03 FE 07 <sub> …` inside a DDC/CI frame.
- Where a checksum is used: `C = ~(sum of all data bytes)` in 32 bits, sent as `(C >> 8) & 0xFF` then
  `C & 0xFF` at the end of the stream.
- After each write the host waits 300 ms (300 ms steps, interruptible).
- Retries: 3D LUT packets and single commands up to 5 attempts, gamma chunks up to 3; after a full
  gamma upload 10 x 300 ms.
- Channel order is R, G, B (component 0 = R).

| Data | Realtek | MStar | PMU |
|---|---|---|---|
| 3D LUT `FE 07 09` | 12-bit BE, RGB interleaved, 3 sections, checksum | `FE 07 11` scale, then signed deltas from the 17^3 identity grid, checksum | MStar delta format only |
| Pre-gamma `FE 07 07` | 4097 to 1025 points, 3-segment compression, 12-bit pairs, 3 x 0x606 bytes, 49 x 32-byte packets per channel | 3 x 1024 BE16, 64 x 32 bytes per channel | one curve, 129 points, 10 x 22 bytes |
| Post-gamma `FE 07 04` | 2^20 to 1099 non-uniform points, BE16, 3 x 0x898 bytes, 69 x 32 bytes | like MStar pre-gamma | as Realtek |
| Matrix `FE 07 05` | diagonal − 1, x2048, 12-bit two's complement, checksum | round(x1024), 13-bit two's complement BE16, then `FE 07 06` | as Realtek with x1024 |
| Uniformity `FE 07 0A` | factory data, no upload path | – | – |

### 3D LUT

Realtek: each 16-bit node value is `v = min(x >> 4, 0xFFC)` stored left-aligned big-endian
(`v >> 4`, `(v << 4) & 0xF0`); the stream is R G B per node (6N bytes) plus checksum. It is split
into three byte sections of 2N bytes; packet `p` of section `c` is `03 FE 07 09 <p> <c>` plus P
bytes. The packet count uses N (not 2N) in its remainder test, and the last packet of section 2
also carries the checksum. Combinations where `2N mod P = 0`, or where the checksum does not fit,
are not handled.

MStar/PMU: the grid is fixed at 17 per axis with R fastest (`i = r + 17g + 289b`). Each component
value is `v = x >> 6` (10 bits); the base is `1023` at grid index 16, otherwise `64 * index`, and
`d = v - base`. A scale `s` (1, 2, 4 or 8) covers every delta, sent first as `03 FE 07 11 <log2 s>`.
Each delta is `q = trunc(d / s)`: non-negative sent as-is, negative as `0x80 | |q|`. The stream is
`[R: N][G: N][B: N]` plus checksum, packetised per component as `03 FE 07 09 <p> <c>`.

### Pre-gamma

Realtek: three 4097-entry int curves, point `j` taken at index `4j` (1025 points). Compression:
`x` if `x < 0x1000`, `x >> 2` if `x < 0x4000`, else `x >> 4` (always 12 bits). Pairs pack into 3 bytes
(even `j`: `y >> 4`, `(y & 0xF) << 4`; odd `j`: `+ y >> 8`, `y & 0xFF`). Segment-boundary bytes at
0x603–0x605 hold the last A index, the last B index and their high nibbles. Block per channel
0x606 bytes; checksum over 0x1212 bytes at 0x1212. Packets `p = 0…48`: `03 FE 07 07 <p> <ch>` plus
32 bytes; R and G also carry the first 2 bytes of the next block.

PMU: one shared curve, point `j` at index `32j` (128 points) plus the last point (always `>> 4`).
Same packing; 0xC3/0xC4 hold the segment ends; checksum over 0xC5 bytes. 10 packets of 22 bytes
`03 FE 07 07 <p> 00`; trailing bytes from `0xC7` are zero.

MStar: three 1024-entry curves as BE16 (`x & 0xFFFF`), R at 0x000, G at 0x800, B at 0x1000,
checksum over 0x1800 bytes; 64 packets per channel, the last B packet is 34 bytes.

### Post-gamma

Realtek: three 2^20-entry int curves sampled at 1099 non-uniform points (k 0–3 step 1, 4–6 step 4,
7–21 step 16, 22–49 step 64, 50–73 step 256, 74–81 sent as 0, 82–1097 step 1024, 1098 = 0xFFFFF),
each BE16 plus one 0 word (0x898 bytes per channel). Checksum over 0x19C8 bytes; 69 packets
`03 FE 07 04 <p> <ch>` of 32 bytes; R/G trailing bytes from `0x898` and B from `0x89A` are zero. MStar uses the MStar pre-gamma layout with `FE 07 04`.

### Matrix

Realtek: nine row-major doubles, diagonal sent minus 1. `f = m * 2048`; `v = int(f)` for `f >= 0`, otherwise `v = int(4096 - |f|)` (12-bit two's complement). Two bytes per element: `b0 = ((v mod 8) << 5) | sign` (`sign = 1` if `m < 0`), `b1 = (v >> 3) & 0xFF`; if that yields `b0 = 1, b1 = 0` for a negative value, `b0` becomes 0. 18 bytes plus checksum, no EEPROM command. PMU: subtract 1 from each diagonal, move values with |m| ≥ 1 one step toward zero, then scale by 1024.

MStar: `v = round(m * 1024)` (half away from zero); if `m < 0` and `v = 0`, set `v = -1`; then negative values map to `v + 8192` (13-bit two's complement) as BE16, no checksum. Then 10 x 300 ms, `03 FE 07 06` (save), 10 x 300 ms.

## Model families

| Family | Capability |
|---|---|
| SW | Hardware calibration: uniformity, read-back target |
| PD | Software calibration only (ICC / video LUT) |
| PV | Listed calibration models; transport depends on the exposed bridge |
| SL / SH | Other model series; no transport difference known |

The model does not select the transport: the monitor exposes either the FT232H or the HID bridge.
The `FD`/`FE`/`FF` pages are multiplexers, so a plain one-byte MCCS read of `FE`, `FF` or `FD` is not
a valid command. The same frames might also be accepted over the video-cable DDC because the format is DDC/CI, but this is unverified; USB only is established.

## Never-write and destructive operations

These change stored calibration or factory data and must never be written:

- `FE 07 06` save calibration mode to EEPROM
- `FE 01 02` RGB gain EEPROM
- LUT, matrix and uniformity writes (`FE 07 04`, `05`, `07`, `09`, `0A`)
- `FF 06` maintenance date
- `FF 0F` calibration slot names
- `FF 17` embedded calibrator (motor, correction date/matrix, auto-calibration run, `FF 17 0A` refresh)
- `FF 15` calibration settings, `FE 13 04`–`07` linear-table loads, `FD 02 01` flag-name writes
- `03 D2` asset tag (magic `50 58`)

Recovery after an accidental write is a factory reset of the calibration mode or a new hardware
calibration.
