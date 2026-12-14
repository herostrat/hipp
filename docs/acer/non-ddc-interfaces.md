# Acer non-DDC interfaces

Peripheral and host-side functions that are not VCP registers and therefore
are not part of the catalog.

## Ambient light and proximity sensors

- USB HID bridge: Silicon Labs `10C4:EACA` or Acer MCU `042E:AC0A`.
- Sensor chips: Capella CM3328 or CM36781 (ambient light and proximity).
- Sensor data is read over USB HID directly, not through DDC/CI.

## Refresh-rate overclocking

- Monitor overclock is applied through an EDID vendor tag (`TAG_OVERCLOCK_REFRESH_RATE`), not a VCP control.

## Host-side features

- **USB Display:** mirroring/extension over USB using host streaming; not a monitor control protocol.
- **Miracast and FaceID:** host/OS features; no DDC/CI register interface.
- **Local control endpoint:** a host-side WebSocket client on `ws://127.0.0.1:3001` is used only for `SetDisplayMode`; it is not a remote monitor protocol.
- **Aim point and sniper:** software overlays; the aim point position is stored host-side, not in a VCP register.

## Lighting

- Predator LED zone control is not exposed through the DDC/CI register set described in [Acer register reference](registers.md); the exact lighting protocol is not established by this register set.
