# Catalog schema and register template

The catalog is a set of JSON layers loaded at runtime. The standard MCCS layer
lives in `layers/standard/mccs.json`; vendor layers live one directory below
`layers/`, for example `layers/samsung/vendor.json`. The loader reads every
regular `.json` file at the catalog root or one directory below it.

Layer files use `layer.schema.json`; shared definitions use
`profile.schema.json`. Both schemas use JSON Schema draft 2020-12 (including
sibling keywords next to `$ref`) and can be referenced from editors for
validation and completion. The schemas describe the structural contract; the
Rust loader additionally validates regex syntax and a few semantic
constraints such as non-blank names and level-specific selector rules. The
loader is normative when the two differ. Relative `$ref` values resolve
locally inside this directory.

## Layer selection

Layers are applied from least to most specific:

1. `standard`
2. `vendor`
3. `family`
4. `model`
5. `firmware`

A selector matches EDID identity (`mfg`, `product_code`), the display name
(`display_names`, `model_name_pattern`, `model_name_excludes`), firmware, or
the parsed capabilities string (`capabilities_pattern`, `capability_token`,
`advertised_all`, `uses_vcp_subcodes`). A layer has a unique `scope.id`.
`scope.extends` selects an optional parent layer on the same level. Matching
siblings on the same level are an error instead of an implicit choice.

`registers` replace definitions at the same address. `overrides` patch an
existing standard or inherited definition and may set `format`, `access`,
`note`, and `excluded_values`. Vendor layers should normally keep only what
differs from standard MCCS: vendor-only addresses, different value formats,
different access rules, or documented compatibility quirks.

## Minimal vendor layer

```json
{
  "$schema": "../../layer.schema.json",
  "schema_version": 1,
  "scope": {
    "level": "vendor",
    "id": "acme",
    "match": [{"mfg": "ACM"}]
  },
  "registers": [
    {
      "address": "E0",
      "name": "Overdrive",
      "format": {
        "kind": "enum",
        "labels": [
          {"value": 0, "label": "Off"},
          {"value": 1, "label": "Normal"},
          {"value": 2, "label": "Fast"}
        ]
      },
      "access": {
        "mode": "read_write",
        "write_risk": "reversible",
        "data_kind": "scalar"
      }
    }
  ],
  "overrides": [
    {
      "address": "60",
      "access": {
        "mode": "read_write",
        "write_risk": "disruptive",
        "data_kind": "scalar",
        "write_policy": "forbidden"
      }
    }
  ]
}
```

A model or firmware layer can narrow the match and override inherited
definitions. Layer files under `layers/<vendor>/` use
`"$schema": "../../layer.schema.json"`; a layer directly under `layers/`
uses `"$schema": "../layer.schema.json"`. Example firmware layer:

```json
{
  "$schema": "../../layer.schema.json",
  "schema_version": 1,
  "scope": {
    "level": "firmware",
    "id": "acme.x1.2.1",
    "match": [{"mfg": "ACM", "product_code": 4101, "firmware": "2.1"}]
  },
  "overrides": [
    {
      "address": "14",
      "format": {
        "kind": "enum",
        "labels": [
          {"value": 1, "label": "sRGB"},
          {"value": 5, "label": "6500 K"}
        ]
      }
    }
  ]
}
```

## Register fields

- `address`: two hex digits (`"10"`, `"DC"`) or six hex digits for an extended
  address (`"F8E151"`). Extended replies may omit the item tag; set
  `allow_zero_item` only for such definitions.
- `name`: short human-readable label.
- `format`: how the 16-bit current reply field is decoded. Omitted means raw.
  - `{"kind":"raw"}` prints no decoded value.
  - `{"kind":"hex"}`, `continuous`, `version` format the numeric value.
  - `numeric` supports `unit`, `part`, `scale`, `offset`, `valid_raw`,
    `scale_by_reported_max`, `unavailable_bytes`, and `include_ml`.
  - `enum` maps values to labels and supports a byte `part` and `fallback`.
  - `packed_bytes` decodes high and low bytes as separate fields.
  - `bit_fields` maps masks to named fields with optional labels.
  - `flags` decodes bit flags and an `empty` label.
  - `selected` chooses a format from a reply field (current or maximum),
    optionally another register. It supports exact values, ranges, a mask,
    and a fallback.
  - `ranges` maps inclusive ranges to one label.
- `excluded_values`: current values that must stay undecoded.
- `access`: `mode`, `write_risk`, `data_kind`, optional `write_policy`,
  `direct_read_blocked`, `read_when`, `conditions`, `documented_range`, and
  multiplexed `selectors`.
  - `write_policy: "forbidden"` marks an explicit prohibition. Omission never
    grants write permission; this tool performs no writes.
  - Direct Get VCP reads require `mode` `read_only`, `read_write`, or `status`
    with `data_kind` `scalar` or `bitfield`, and no `direct_read_blocked`.
    Extended reads also require advertisement in the display capabilities.
  - `read_when` requires another one-byte register to return a listed value
    before this register is read.
  - `selectors` describes subcode registers selected by a high byte.
- `note`: optional concise explanation of byte layout, limitations, or
  side effects. Keep it focused on protocol behavior and limitations.

## Read policy

`scan` builds its plan from the selected profile and live capabilities.
Directly readable catalog definitions are scanned; advertised one-byte
addresses are also read, and captured as raw replies when no decoder is
available. Extended addresses are read only when defined and advertised.
`--probe` permits unadvertised one-byte probes but never bypasses blocked,
selector, action, table, or write-only definitions. A layer can require
advertisement for its reads with `read_advertisement`. `--dry-run` prints the
plan without opening an I2C device.

## Decoding examples for templates

```json
{
  "address": "14",
  "name": "Color Preset",
  "format": {
    "kind": "selected",
    "selector": "maximum",
    "mask": 65280,
    "cases": [
      {"value": 0, "format": {"kind": "enum", "part": "low_byte", "labels": [
        {"value": 1, "label": "sRGB"},
        {"value": 2, "label": "Native"}
      ]}},
      {"value": [256, 2560], "format": {"kind": "enum", "part": "low_byte", "labels": [
        {"value": 1, "label": "sRGB"},
        {"value": 5, "label": "6500 K"}
      ]}}
    ]
  }
}
```

```json
{
  "address": "F8E151",
  "allow_zero_item": true,
  "name": "Overdrive",
  "format": {"kind": "enum", "labels": [
    {"value": 0, "label": "Off"},
    {"value": 1, "label": "Weak"},
    {"value": 2, "label": "Medium"}
  ]},
  "access": {"mode": "read_write", "write_risk": "reversible", "data_kind": "scalar"}
}
```
