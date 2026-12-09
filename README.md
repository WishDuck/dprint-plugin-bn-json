# dprint-plugin-bn-json

[dprint](https://dprint.dev) plugin for [BN](https://github.com/cataclysmbn/Cataclysm-BN/) JSON files

[Try it in the dprint playground](https://dprint.dev/playground/#code/NobwRALgngDgpmAXGA4gUQHJoEoEkDCYANGAJYAmSYATgPYDGA1sWAHYCGAtgouAM4RqVOkzABfEgDMANuwDmfJMDAAVbAEEAIjgD66gGoB5XJrABdEnQDuixMoB09lo-NizAKCA/config/N4KABGBEAuBOCGBLANogdgcwMIHsC2e8AzpAFxTzIDu8AniSAL4hA/plugin/BYFxAcGcC4HpfAGwK4HMCWA7SA6AJuAE5Yj4CmAbrAMYCGIt1iAnpALYBGmsXAtAFaQA9pl6J6ZSKQDutdkA/ext/json)

## Usage

add to `dprint.json`:

```json
{
  "bnJson": {
    "trailingCommas": "always"
  },
  "includes": ["data/**/*.json", "data/**/*.jsonc"],
  "plugins": ["https://github.com/cataclysmbn/dprint-plugin-bn-json/releases/download/v0.2.0/plugin.wasm@<sha256>"] // SHA from https://github.com/cataclysmbn/dprint-plugin-bn-json/releases
}
```

- `.json` will be formatted identical to [`json_formatter`](https://github.com/cataclysmbn/Cataclysm-BN/tree/main/tools/format) byte-for-byte
- `.jsonc` will be formatted with [dprint-plugin-json](https://github.com/dprint/dprint-plugin-json)

## Benchmark

https://github.com/cataclysmbn/dprint-plugin-bn-json/actions/runs/48230629770

on 2,935 JSON files under `data/` from Cataclysm-BN [v0.13.0](https://github.com/cataclysmbn/Cataclysm-BN/releases/tag/v0.13.0)

| Command | Mean [s] | Speedup |
|:---|---:|---:|
| `json_formatter`, 1 process per file | 6.978 ± 0.062 | |
| `json_formatter`, 4 processes | 2.314 ± 0.017 | 3.0x |
| `dprint`, 1 thread | 0.423 ± 0.006 | 16.5x |
| `dprint`, 4 threads | 0.208 ± 0.004 | 33.5x |
| `dprint`, 4 threads, cold cache | 0.378 ± 0.003 | 18.5x |

## Formatting

same as [`JsonOut`](https://github.com/cataclysmbn/Cataclysm-BN/blob/453e41a7e0a8bef545fe1e928cd6ecb8a6dd333d/src/json.cpp#L2470) and [`format()`](https://github.com/cataclysmbn/Cataclysm-BN/blob/453e41a7e0a8bef545fe1e928cd6ecb8a6dd333d/tools/format/format.cpp#L16):

- top-level values, direct children, and multi-element `"rows"` and `"blueprint"` arrays will always wrap
- deeper arrays and objects stay on one line up to 120 bytes
- empty arrays and objects format as `[  ]` and `{  }`
- trailing commas are removed

except one difference that comments are illegal (use .jsonc)

## Development

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --features wasm
# builds as target/wasm32-unknown-unknown/release/dprint_plugin_bn_json.wasm
```

to run tests (`bn_data` to check zero diff against local Cataclysm-BN `data/` dir):

```sh
cargo test
BN_DATA=path/to/Cataclysm-BN/data cargo test --release --test bn_data -- --include-ignored
```

to benchmark against a specific BN version, run **bench** workflow in GitHub Actions with `bn_ref`

## License

- [AGPL-3.0-only](LICENSE)
- included `dprint-plugin-json`: [MIT](licenses/dprint-plugin-json.txt)
