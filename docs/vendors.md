# Monitor register documentation

The canonical developer reference is `registers.md` in each manufacturer
directory; see the [documentation overview and access legend](README.md). Each file uses the same structure:
identification, registers, model selection, quirks and safety.

| Manufacturer | EDID IDs | Register reference |
|---|---|---|
| Acer / Predator / ConceptD | `ACR` | [acer/registers.md](acer/registers.md) |
| AOC / AGON / Envision | `AOC`, `EPI` | [aoc/registers.md](aoc/registers.md) |
| ASUS / ROG / TUF / ProArt / ZenScreen | `AUS` | [asus/registers.md](asus/registers.md) |
| BenQ / ZOWIE | `BNQ` | [benq/registers.md](benq/registers.md) |
| Dell / Alienware | `DEL` | [dell/registers.md](dell/registers.md) |
| Gigabyte / AORUS | `GBT` | [gigabyte/registers.md](gigabyte/registers.md) |
| HP / OMEN | `HPN`, `HWP` | [hp/registers.md](hp/registers.md) |
| Lenovo / ThinkVision / Legion | `LEN` | [lenovo/registers.md](lenovo/registers.md) |
| LG | `GSM` | [lg/registers.md](lg/registers.md) |
| MSI | `MSI` | [msi/registers.md](msi/registers.md) |
| Philips / Evnia | `PHL` | [philips/registers.md](philips/registers.md) |
| Samsung | `SAM` | [samsung/registers.md](samsung/registers.md) |
| ViewSonic | `VSC` | [viewsonic/registers.md](viewsonic/registers.md) |

Machine-readable definitions live in
[`profiles/layers/`](../profiles/layers/) with the schema
and register template in [`profiles/SCHEMA.md`](../profiles/SCHEMA.md).
Detailed hardware notes remain separate from this reference.

## Additional protocol references

- Acer: [non-DDC interfaces](acer/non-ddc-interfaces.md)
- BenQ: [USB hardware calibration](benq/usb-calibration.md)
- Gigabyte: [USB bridge and crosshair](gigabyte/usb-bridge.md)
- HP: [USB calibration](hp/usb-calibration.md)
- MSI: [USB HID protocol](msi/usb-hid.md)
- ViewSonic: [USB calibration](viewsonic/usb-calibration.md)
- ASUS: [vendor API and accessories](asus/vendor-api-and-accessories.md)
- BenQ: [ZOWIE XL-K profile format](benq/zowie-profiles.md)
- Samsung: [legacy host protocol](samsung/legacy-host-protocol.md)
