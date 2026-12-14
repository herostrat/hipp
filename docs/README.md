# Vendor register reference

Developer-facing register documentation. Each manufacturer has one file with
the same structure. The catalog layers in `profiles/layers/` are the
machine-readable source of truth; these documents explain how to identify a
display and how to interpret its vendor-specific registers and quirks.

The [manufacturer and protocol reference index](vendors.md) lists additional
protocol documents per vendor. Standard MCCS registers are defined in
`profiles/layers/standard/mccs.json` and the schemas under `profiles/`. Manufacturer files list only
vendor-specific registers, repurposed standard addresses, value tables that
differ from MCCS, selectors, and read restrictions.

## Vendors

| Manufacturer | EDID manufacturer IDs | Register reference |
|---|---|---|
| Acer / Predator / ConceptD | `ACR` | [acer/registers.md](acer/registers.md) |
| AOC / AGON (TPV) | `AOC`, `EPI` (Envision) | [aoc/registers.md](aoc/registers.md) |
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

## Document structure

Every manufacturer file uses these sections in this order:

1. `## Identification` — EDID ID, capabilities markers, layer/model selection,
   series variants.
2. `## Registers` — register tables with address, name, access, values/meaning.
3. `## Model selection` — model/family/product-code/name rules and per-model
   differences; one sentence when no model table exists.
4. `## Quirks and safety` — read restrictions, byte-order/selector rules,
   destructive actions, ambiguities.

Use these access codes in register tables:

| Code | Meaning |
|---|---|
| `ro` | read only |
| `rw` | readable and writable |
| `wo` | write only |
| `selector` | write selector then access data |
| `action` | triggers a command |
| `status` | firmware-controlled state |
| `echo` | plain read returns no usable data |
| `unknown` | access or meaning unknown |
| `mixed` | row groups registers with different access; see values/meaning |
| `blocked` | access is read-only or status, but direct reads are blocked |

Add `never write` in the notes when writing is prohibited. Keep values compact:
hex values where the protocol is hex, decimal only where the catalog uses
decimal. Write only protocol facts: omit history, credits, and external links. Prefer short notes over prose.
