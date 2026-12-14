# HP

## Identification

- EDID manufacturer `HPN` or `HWP` selects the HP layers; other IDs do not match.
- Capabilities `vcp(...)` with a nested list `XX(YY(...))` selects the subcode (V2) layer.
- No nested list selects the legacy layer, which requires advertised `DC` and direct `DC` values.
- After a V2 match, plain-read `F5(00)`: VCP code version `high.low` when `0 < value < 9999`.
- All other standard MCCS codes keep their standard meaning except `14` and `DC` below.
- Address numbers collide with other vendors; select the HP table by EDID first.
## Registers

| Address | Name | Access | Values / meaning |
|---|---|---|---|
| `14` | Select Color Preset | `rw, never write` | `01` sRGB, `02` DisplayNative, `03` FourK, `04` FiveK, `05` SixFiveK, `08` NineThreeK, `09` TenK, `0A` ElevenFiveK, `0B` FirstUser, `0C` SecondUser, `0D` ThirdUser, `0E` Reading, `0F` Night, `11` TheftPinChangeFail (collision), `12` DICOM0, `13` DICOM2 |
| `DC` | Viewing modes | `selector` | Subcodes below; legacy direct values in the `DC` subsection |
| `E0` | Subcode register E0 | `selector, never write` | Aspect, video levels, input names, USB/KVM binding; subcodes below |
| `E1` | Subcode register E1 | `selector` | Dimming, PIP, timers, audio, HDR, menus, resets; subcodes below |
| `E2` | Subcode register E2 | `selector, never write` | Zone 1 lighting; subcodes below |
| `E3` | Subcode register E3 | `selector, never write` | Zone 2 lighting; subcodes below |
| `E5` | Color Gamut | `rw, never write` | `00` Full, `01` sRGBD65, `02` Rec709/BT709, `03` AdobeRGBD65, `04` Rec601, `05` DCI-P3, `06-0B` Custom1-6, `0C` Custom7, `0E` DCIM |
| `E6` | Input Auto Switch | `rw, never write` | `00` Off, `01` On; may switch the active input |
| `E7` | Hot Plug Detection | `rw, never write` | `00` LowPower, `01` AlwaysActive |
| `E8` | Subcode register E8 | `selector, never write` | Sleep/power timers, weekdays, power button; subcodes below |
| `E9` | Subcode register E9 | `selector, never write` | MPRT, gaming and presence features; subcodes below |
| `EA` | Dynamic Contrast | `rw, never write` | `00` Off, `01` On |
| `EB` | Subcode register EB | `selector, never write` | Response time; subcode below |
| `ED` | Subcode register ED | `selector, never write` | Sync display mode; subcode below |
| `EF` | Power Consumption Pointer | `unknown, never write` | `01-05` Location1-5; pointer for `F0`, direct read blocked |
| `F0` | Power Consumption | `ro` | Power value at the `EF` pointer |
| `F2` | Subcode register F2 | `selector, never write` | Split screen, TTS; subcodes below |
| `F3` | Privacy Mode | `rw, never write` | `00` Disabled, `01` Enabled, `02` ToggleSureView, `03-0C` PrivacyLevel1-10 |
| `F4` | Subcode register F4 | `selector, never write` | FPS/timer overlay, crosshair, markers; subcodes below |
| `F5` | Monitor information | `selector, never write` | Version/identity strings, read-only subcodes below |
| `F8` | Webcam information | `selector, never write` | Webcam VID/PID and USB features, read-only; subcodes below |
| `F9` | Calibration Channel | `unknown, never write` | Never read or write; calibration-table carrier including flash erase |
| `FA` | Theft Deterrence | `rw, never write` | `00` Disabled, `01` EnabledConsumer, `02` EnabledEnterprise; direct read blocked |
| `FB` | Theft Time Out | `rw, never write` | Theft-deterrence timeout; direct read blocked |
| `FC` | Theft Low Pin | `rw, never write` | Low PIN part; private, never log; direct read blocked |
| `FD` | Theft High Pin | `rw, never write` | High PIN part; private, never log; direct read blocked |
| `FE` | Theft Mode | `rw, never write` | `00` Off, `02` Enable; direct read blocked |
### DC

| Subcode | Name | Values / meaning |
|---|---|---|
| `00` | Viewing modes | `00` FullNative, `01` sRGBD65, `02` BT709D65, `03` AdobeRGBD65, `04` BT601, `05` P3D65, `06` BT2020, `07` EPD, `08` sRGBD50, `09` AdobeRGBD50, `0A` DICOM, `0B-0F` SDRCustom1-5, `10` SDRLowBlueLight, `11` ReadingMode, `12` Night, `13` Warm, `14` Cool, `15` Neutral, `16` Standard, `17` Gaming, `18` Vivid, `19` Movie, `1A` Cinema, `1B` Multimedia, `1C` Photo, `1D` HPEnhance, `1E` CustomRGB, `1F` DesignWeb sRGBD65, `20` DesignPrint sRGBD50, `21` Photography P3D65, `22` HDVideo BT709, `2A` GameRemaster, `2B` ColorMatch, `2C` ECO, `2D` FPS, `2E` RPG, `2F` RTS, `30` PQHDR10, `31` HLG, `33` DisplayP3, `34` sRGB, `35` AdobeRGB, `36` BT709, `50-5F` UserCalib1-16 |
| `06` | Reset menu to unity values | `01` reset (`action`, destructive) |
| legacy | Direct `DC`, no subcode | `00` Text, `02` Custom, `03` Movie/Cinema, `04` Photo, `05` Gaming, `06` HPEnhancePlus, `07` LowBlueLight, `08` Reading, `09` Night, `0A` Technicolor, `0B` Multimedia, `0C` Warm, `0D` Neutral/Standard, `0E` Cool |
### E0

| Subcode | Name | Values / meaning |
|---|---|---|
| `00` | Aspect Ratio | `00` FillToSource, `01` FillToWidth, `02` FillToHeight, `03` 16:9, `04` 1.85:1, `05` 2.39:1, `06` 4:3, `07` 21:9, `08` 32:9, `09` TopAndSide, `0B` PixelForPixel, `0C` True2k, `0D` FillToScreen, `0E` 3:4 |
| `01-02` | True Pixel Scaling; Video Levels | `01`: `00` Off, `01` On; `02`: `00` Limited, `01` Full, `02` Auto, `03` ContentControlled |
| `03-05` | DP1 Name; DP2 Name; HDMI1 Name | `00` Workstation1, `01` Workstation2, `02` Laptop, `03` Windows, `04` Linux, `05` macOS, `06` Master, `07` Playback, `08` Client, `09` UserCustom; DP2 reads back with DP1 labels and `06` UserCustom, `07` Master, `08` Playback, `09` Client |
| `06-09` | HDMI2 Name; HDMI3 Name; USB-C1 Name; USB-C2 Name | Same name values as above, except HDMI2 has no `01`; HDMI3 ends at `06` UserCustom; USB-C1/2: `06` Android, `07` iOS, `08` UserCustom |
| `0A` | USB auto-detect / KVM switch | `00` AutoDetect (KVM Off), `01` USB1Only (KVM On), `02` USB2Only, `03` USB3Only, `04` BindPortsToSpecificInput |
| `0B-0D` | USB1 Bind; USB2 Bind; USB3 Bind | `00` DP1, `01` DP2, `02` HDMI1, `03` HDMI2, `04` HDMI3, `05` USB-C1, `06` USB-C2; `0D` also `07` SwitchInputToUSB1Binding, `08` ToUSB2, `09` ToUSB3 |
| `0E` | Show Blue Channel | `02` On, `03` Off |
### E1

| Subcode | Name | Values / meaning |
|---|---|---|
| `00` | Local Dimming | `00` Off, `01` On, `02` Toggle |
| `01` | Variable Backlight Mode | `00` Gaming, `01` Hybrid, `02` Desktop |
| `02-03` | Multi Monitor Align; Align Color | `02`: `00` Off, `01` On; `03`: `00` White, `01` Red, `02` Green, `03` Blue, `04` Yellow, `05` Purple, `06` LightBlue, `07` Orange, `08` Black |
| `04` | DDC/CI control | `00` Off, `01` On, `02` MagicOn, `03` Color menu, `04` Brightness menu, `05` Contrast menu, `06` Information, `07` NextInput, `08` NextActiveInput, `09` SwapPowerModes, `0A` Volume menu, `0B` Regulatory menu, `0C` Regulatory next page |
| `05-09` | Wireless Charging; USB Hub; Wireless Video; USB Camera; Card Reader | `00` Off, `01` On each; `07` also `02` Reset, `03` Recovery |
| `0B-0D` | Custom Logo; Power Delivery; Speaker Self Test | `0B`: `00` Support, `01` Address; `0C`: `00` Off, `01` On; `0D`: raw trigger |
| `0E-10` | Hot Plug Initiate; Auto Sleep; Power On Recall | `00` Off, `01` On each |
| `11-14` | PIP/PBP; PIP Mode; PIP Size; PIP Position | `11`: `00` Off, `01` On; `12`: `00` PIP, `01` PBP, `02` QuadPIP; `13`: `00` Enlarge, `01` Reduce, `02` Max, `03` Min, `04` Default, `20-27` Step0-7; `14`: `00` TopLeft, `01` TopRight, `02` BottomLeft, `03` BottomRight |
| `15-18` | PIP fine H/V Position; PIP Primary Input; PIP Secondary Action | `15-16` continuous; `17` raw; `18`: `00` ToggleInputs, `01` ResetAllPIP, `02` OpenPIPMenu |
| `19` | Screen Conditioner | `00` Off, `01` On, `02` Start, `03` Cycle, `04` Sweep, `05` FullWhite, `06` RandomPixels, `07` NoSignalOff, `08` NoSignalOn, `09` Reset |
| `1A-1F,21` | Daily Timer; Dark Screen; Day; Time HH/MM; Off Time HH/MM | `1A-1B`: `00` Off, `01` On; `1C-1F,21`: continuous (`1F` Off HH, `21` Off MM; no `20`) |
| `22-23,26` | Screen Saver; Continue After Interrupt; Gamma | `22`: `00` Off, `01` On; `23`: `00` only; `26`: `00` Native, `01` 1.8, `02` 2.0, `03` 2.2, `04` 2.4, `05` BT1886, `06` ST2086PQ, `07` 2084PQclip |
| `27` | Reset | `00` GamingMenu, `01` ColorMenu, `02` ImageMenu, `03` InputMenu, `04` PowerMenu, `05` OSDMenu, `06` AudioMenu, `07` ManagementMenu, `08` USBConfigMenu, `09` BrightnessMenu, `0A` MasterReset, `FF` ExitMenus |
| `28-34` | HDR; Bluetooth; Bluetooth Pen; FW Auto Update; RGB Gain; Audio Follows Video; PC Analog Audio; RGB Bias; DP/HDMI/USB-C Audio; Stereo; BangOlufsen | `28`: `00` Off, `01` On, `02` Auto, `03` AutoOn, `04` AutoOff; all others `00` Off/Disabled, `01` On/Enabled |
| `35-36` | DisplayPort Mode; Power Mode | `35`: `00` DP1.1, `01` DP1.2, `02` DP1.4, `03` DP2.0, `04` DP2.1, `0F` Auto; `36`: `00` PowerSaver, `01` Performance, `02` Balanced, `03` Custom |
| `39` | USB-C Configuration | `00` 3840x2160@60/USB2, `01` 3840x2160@30/USB3, `02` 2560x1440@60/USB2, `03` 2560x1440@60/USB3, `04` 3440x1440@100/USB2, `05` 3440x1440@60/USB3, `06` 1920x1200@60/USB2, `07` 1920x1200@60/USB3, `08` Video/USB2, `09` Video/USB3, `0A` 5120x2160@60/USB2, `0B` 5120x2160@60/USB3, `0C` 3840x2160@60/USB3, `0E` Video/USB3.2, `0F` Auto |
| `3A-40` | Menu Size; Menu H/V Position; Menu Transparency; Menu Timeout; Menu Rotation; Status Window | `3A`: `00` Auto, `01` Normal, `02` Large; `3B-3C,3E` continuous; `3D`: `00` Off, `01-07` Level1-7; `3F`: `00` AutoOff, `01` AutoOn, `02` Landscape, `03` Portrait90, `04` Flipped180, `05` Flipped270; `40`: `00` Off, `01` Top, `02` Middle, `03` Bottom |
| `41-4A` | OSD Messages: PresetChange, PowerOnLogo, NoInputWarning, PowerModeMessage, PowerModeChange, USBHostDetection, ConfirmUSBHostSwitch, USBHostSelected, USB-C MS OS, ConfirmChange | `00` Off, `01` On each |
| `4B-55` | USB Host; Burn-in; Quick Brightness; Screen Pattern; Anti-Aliasing; Color Blind; Input Switch Time; Swift Pairing; Brightness Quick Full/Restore; Configure Quick Adjust | `4B`: `00` AutoOn, `01` AutoOff, `02` USBCHost, `03` USB3Host; `4C`: `00/01`; `4D`: `00` Off, `01` On, `02` Toggle, `03` OpenBrightnessMenu; `4E`: `00` Black, `01` 50%Gray, `02` White, `03` Red, `04` Green, `05` Blue, `06` ColorBars, `07` GrayRamp, `08` Checkerboard; `4F`: `00` Off, `01` On, `02-04` Level1-3; `50`: `00` Off, `01` Protanopia, `02` Deuteranopia, `03` Tritanopia; `51`: `00` 20s, `01` 15s, `02` 10s, `03` 5s, `04` 3s; `52`: `00` Off, `01` Start; `53-54`: `00` Off, `01` On, `02` Toggle; `55` continuous |
| `5B,6B,6C,6E,73,75` | Device Bridge Transfer; Audio Preset; Mic Noise Cancellation; Audio DSP Mfr; Audio Menu; IT Device Bridge Transfer | `5B,75`: `00` Off, `01` On; `6B`: `00` Music, `01` Movie, `02` Voice, `06` Media, `07` HyperXGaming, `08` Custom, `09` DTSMusic, `0A` DTSVideo; `6C`: `00/01`; `6E`: `00` Synaptics, `01` Realtek; `73`: `00` Disabled, `01` Enabled |
### E2 / E3

| Subcode | Name | Values / meaning |
|---|---|---|
| `E2 00` / `E3 00` | Zone1 / Zone2 power | `00` Off, `01` On, `02` Toggle; reset: E2 `03` ResetAllZones, `04` ResetZone1; E3 `03` ResetZone2 |
| `01-03,05` | Color Cycle; Screen Glow; Breathing; Task Light (per zone) | `00` Off, `01` On each |
| `04` | Breathing Speed (per zone) | `00` Slow, `01` Medium, `02` Fast |
| `06` | Static Color (per zone) | `00` White, `01` Red, `02` Green, `03` Blue, `04` Yellow, `05` Purple, `06` LightBlue (E3: HPBlue), `07` Orange, `08` Custom, `09` Black |
| `07` | Random Color Interval (per zone) | `00` 10s, `01` 30s, `02` 1m, `03` 5m, `04` 10m, `05` 20m, `06` 30m, `07` 45m, `08` 1h, `09` 2h, `0A` 3h, `0B` 4h; E2 only: `0C` 1s, `0E` 5s, `0F` 45s |
| `08` | LED Brightness (per zone) | `00` Off, `01-0A` Step1-10 |
| `09-0B` | LED Red/Green/Blue Gain (per zone) | continuous |
| `0C` | E2 Apply to All Zones; E3 Copy Zone1 | `00` Off, `01` On |
### E8

| Subcode | Name | Values / meaning |
|---|---|---|
| `00` | Sleep Timer | `01` Off, `02` On, `03` SleepNow |
| `01-06` | Sleep Timer Current HH/MM; Sleep Time HH/MM; On Time HH/MM | continuous; writing `FF` to `06` resets all sleep-timer functions |
| `07` | Power Off Timer | `01` Off, `02` On |
| `08-0B` | Power Off Timer Current HH/MM; Off Time HH/MM | continuous |
| `11-17` | Weekdays Sunday-Saturday | `00` Off, `01` On each (`17` `01` label is UserCalibDisabled, a collision) |
| `18` | Power Button | `00` Disabled, `01` Enabled |
| `1E,2F,30,32-35` | TTS; DTX Virtual; Downstream RGB Adjust; macOS Color Sync; AI Noise Cancellation; Conference Mode; HDR Clipping | `1E,2F,32,33`: `00` Off, `01` On; `30` continuous; `34`: `00` Zoom, `01` Teams; `35`: `00` 3PBox, `01` 10PBox, `02` FullWhite |
### E9

| Subcode | Name | Values / meaning |
|---|---|---|
| `00` | MPRT | `00` Off, `01` On, `02` Disabled, `03-08` Level1-6, `FF` ResetMenu |
| `01` | MPRT Phase | `01` -3, `02` -2, `03` -1, `04` 0, `05` +1, `06` +2, `07` +3 |
| `02` | MPRT Strobe | `01-06` Strobe1-6 |
| `03` | Edge Enhancement | `01` Off, `02` On |
| `04-07,09,0B-0D` | Shadow Boost; Parental Controls; OverClock; ULMB; Adaptive Contrast; DP/HDMI Deep Sleep; Presence Detection | `00` Off, `01` On each |
| `0A` | Dark Boost | `00` Off, `01-04` Level1-4 |
| `11` | Pixel Refresh | `00` Off, `01` On, `02` Start, `09` Running |
| `1C,2C,2D` | Webcam HDR; Auto Framing; Background Blur | `00` Off, `01` On each |
### EB / ED / F2 / F8

| Subcode | Name | Values / meaning |
|---|---|---|
| `EB 00` | Response Time | `00` Off, `01-06` Level1-6 |
| `ED 00` | Display Mode | `00` FreeSyncOff, `01` FreeSyncOn, `02` NormalOff, `03` NormalOn, `04` GSYNCOff, `05` GSYNCOn, `06` AdaptiveSyncOff, `07` AdaptiveSyncOn |
| `F2 00` | Split Screen | `00` Off, `01` VirtualDualDisplay, `02` PiP, `03` PbP, `04` DeviceBridge, `05` PbP1:3, `06` PbP3:1, `07` VirtualMultipleDisplay, `08` Vdd1:4, `09` Vdd3:4, `0E` VMD2 |
| `F2 04-05` | TTS Adapter; TTS Volume | `04`: `00` NotAttached, `01` Attached; `05`: `00` Low, `01` Medium, `02` High, `03` Max |
| `F8 00-01` | Webcam VID; Webcam PID | continuous, read-only |
| `F8 02` | USB Features | `00` FaceAE, `01` USBAudioPresets, `02` USBNoiseCancellation; read-only |
### F4

| Subcode | Name | Values / meaning |
|---|---|---|
| `00` | FPS Overlay | `00` Off, `01` On, `02` Toggle, `03` ResetFPS, `04` ResetFPSColor, `05` ResetFPSLocation |
| `01-02` | FPS Text Color; FPS Location | `01`: `00` White, `01` Red, `02` Green, `03` Blue, `04` Yellow, `05` Purple, `06` LightBlue, `07` Orange, `08` Black; `02`: `00` TopLeft, `01` TopRight, `02` BottomLeft, `03` BottomRight |
| `03` | Message Timer | `00` Off, `01` On, `02` ResetMenu, `03` ResetMessageMenu, `04` ResetColorMenu, `05` ResetLocationMenu, `06` SpeedrunTimer, `07` CountdownTimer, `08` StartRestart, `09` PauseStop, `0A` ResetTimer |
| `04` | Message Selection | `00-04` Message1-5, `05` ToggleTimer, `06` OpenMenu |
| `05-06` | Timer Text Color; Timer Location | Same color and corner values as `01-02` |
| `07` | Countdown Time | `00-04` 1-5m, `05` 10m, then `06-1B` 15m to 120m in 5m steps |
| `08` | Hide Timer Data | `00` SelectCheckbox, `01` DeselectCheckbox |
| `0A` | Crosshair | `00` Off, `01` On, `02` Toggle, `03` CycleOptions, `04` OpenMenu, `05` ResetMenu, `06` ResetConfigure, `07` ResetColor, `08` ResetLocation, `09` DisableStorage |
| `0B-0E` | Crosshair Color; Max Size X; Max Size Y; Stepping | raw |
| `11` | Crosshair Stepping Options | `00` none, `01-3F` combinations of Options1-6 (bit0 Option1 … bit5 Option6) |
| `12-16,18,1A` | Markers; Marker Aspect; Center Crosshair; Thirds; EBU R95 Safe Area; Caption Safe Area; Marker Color | `12,14-16,18`: `00` Off, `01` On; `13`: `00` Off, `01` 1.85:1, `02` 2.39:1; `1A`: `00` White, `01` Red, `02` Green, `03` Blue, `04` Cyan, `05` Magenta, `06` Yellow |
### F5

| Subcode | Name | Values / meaning |
|---|---|---|
| `00` | VCP Code Version | plain read, version format, read-only |
| `01-06,0A` | DP/HDMI/USB/Bluetooth Version; Panel Native Resolution X/Y; Manufacturer ID | continuous, read-only |
| `0C` | Serial Number | continuous, read-only; private, never log |
| `0B,0D-0F` | Monitor Part Number; Model Name; Panel MFR; Panel PN | string, read-only (protocol below) |
| `11-19` | USB Hub MFR/PN/FW; Scaler MFR/PN; PD Controller MFR/PN/FW; Webcam MFR | string, read-only; wire subcodes `11`=`91`, `14`=`94` |
| `1A-1E` | Webcam PN/FW; FW Package Version; FW Version; HW Revision | string, read-only |
## Model selection

- No per-model register table: EDID `HPN`/`HWP` plus the capabilities advertisement decide the layer and every usable code/subcode.
- Legacy models (no nested subcodes, advertised `DC`) use direct `DC` values only.
- V2 models use subcode registers only for subcodes listed under that code in `vcp(...)`; absence means the feature is not present on that model.
## Quirks and safety

- Subcode read is a write: set `(0x80|subcode)<<8`, wait 200 ms, then read the same code; value is the low byte. Use only advertised subcodes.
- Subcode set is `(subcode<<8)|value` (continuous and non-continuous). Plain reads of subcode registers return no usable selector data (`echo`).
- `F5` strings: for `i=0..255` write `0x8000|(subcode<<8)|i`, wait 200 ms, read; reply bytes are max-high, max-low, current-high, current-low ASCII; stop at NUL or a failed read (max 1024 chars). `F5 00` is the plain-read exception.
- Never read or write `F9` (calibration erase/upload carrier). Never write `FA-FE`: theft deterrence can PIN-lock the display; `FC/FD` PIN parts are private.
- Destructive: `DC 06`, `E1 04=00` (DDC/CI off until re-enabled in OSD), `E1 07=02/03`, `E1 0B`, `E1 27` resets incl. `0A` MasterReset, `E1 2B`, `E9 00=FF`.
- Disruptive: USB hub/binding/host, power delivery and USB-C configuration (`E0 0A-0D`, `E1 06,0C,35,39,4B`), split/PIP, test patterns, burn-in, screen conditioner, timers, power button, deep sleep, hot-plug/auto-switch, overclock and pixel refresh.
- `E0 04` (DP2 name) read-back labels reuse DP1 names; `E0 0A` doubles as KVM Off/On (`00/01`); `E8 17` and `14 11` labels are enum collisions.
- `F5 0C` serial number is private: never log it. `EF` pointer must not be changed to read `F0`.
