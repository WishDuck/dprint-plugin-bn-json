# dprint-plugin-bn-json

A [dprint](https://dprint.dev) Wasm plugin that formats Cataclysm: Bright Nights data files.

- `.json` files: the output is byte for byte the same as the output of
  [`tools/format/json_formatter`](https://github.com/cataclysmbn/Cataclysm-BN/tree/main/tools/format).
- `.jsonc` files: the plugin formats them with [dprint-plugin-json](https://github.com/dprint/dprint-plugin-json)
  0.28.3, the same as the stock dprint JSON plugin.

[Try it in the dprint playground](https://dprint.dev/playground/#code/NobwRALgngDgpmAXGA4gUQHJoEoEkDCYANGAJYAmSYATgPYDGA1sWAHYCGAtgouAM4RqVOkzABfEgDMANuwDmfJMDAAVbAEEAIjgD66gGoB5XJrABdEnQDuixMoB09lo-NizAKCA/config/N4KABGBEAuBOCGBLANogdgcwMIHsC2e8AzpAFxTzIDu8AniSAL4hA/plugin/BYFxAcGcC4HpYMYEMRIQGwJ6QLYCMA7AOgHMBLEYAVzyLIHtYATcAJzIJAFpx0ryCXQlwBWkegVjoUAU0ghYvfhyIB3JLiA/ext/json).
It loads the newest release from GitHub Pages with `"trailingCommas": "always"`, as in [Use](#use). Select `.json` or
`.jsonc` in the file extension list to format the same text both ways.

## Performance

Both formatters write the same bytes for all 2935 `.json` files in `data/` of Cataclysm-BN
[v0.13.0](https://github.com/cataclysmbn/Cataclysm-BN/releases/tag/v0.13.0) (without `data/names`), as committed and
as minified copies. [hyperfine](https://github.com/sharkdp/hyperfine) 2.0.0 timed 20 runs of each command on the
files as committed, with plugin v0.2.0 on a GitHub-hosted `ubuntu-26.04` runner with 4 CPUs
([run](https://github.com/cataclysmbn/dprint-plugin-bn-json/actions/runs/48230629770)). The first row runs
`json_formatter` once per file, like `build-scripts/format-json.sh`.

| Command | Mean Wall Time [s] | Change | Factor |
|:---|---:|---:|:---|
| `json_formatter, one process per file` | 6.978 ± 0.062 |  |  |
| `json_formatter, 4 processes` | 2.314 ± 0.017 | -66.8% | (3.0x faster) |
| `dprint, 1 thread` | 0.423 ± 0.006 | -93.9% | (16.5x faster) |
| `dprint, 4 threads` | 0.208 ± 0.004 | -97.0% | (33.5x faster) |
| `dprint, 4 threads, empty plugin cache` | 0.378 ± 0.003 | -94.6% | (18.5x faster) |

## Formatting rules

The rules come from `JsonOut` in
[`src/json.cpp`](https://github.com/cataclysmbn/Cataclysm-BN/blob/main/src/json.cpp) and `format()` in
[`tools/format/format.cpp`](https://github.com/cataclysmbn/Cataclysm-BN/blob/main/tools/format/format.cpp).

- The top-level value and its direct children always wrap.
- A deeper array or object stays on one line when that line is 120 bytes or shorter.
- A `"rows"` or `"blueprint"` array with more than one element always wraps.
- An empty array or object is written as `[  ]` or `{  }`.
- Strings keep their escapes as written.
- Member names and numbers are written again from their values, with the same rounding and exponent handling as
  `json_formatter`.
- Trailing commas are removed.

`json_formatter` removes comments from a `.json` file. This plugin stops with an error at the first
comment and tells you to rename the file to `.jsonc`.

## Use

Add the plugin to `dprint.json` in a Cataclysm-BN checkout. Each
[release](https://github.com/cataclysmbn/dprint-plugin-bn-json/releases) gives its URL with the checksum:

```json
{
  "bnJson": {
    "trailingCommas": "always"
  },
  "includes": ["data/**/*.json", "data/**/*.jsonc"],
  "plugins": ["https://github.com/cataclysmbn/dprint-plugin-bn-json/releases/download/v0.2.0/plugin.wasm@<sha256>"]
}
```

The options under `bnJson` are the [options of dprint-plugin-json](https://dprint.dev/plugins/json/config/). They
apply only to `.jsonc` files. `.json` files have no options.

To build the plugin from source:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --features wasm
```

The plugin is `target/wasm32-unknown-unknown/release/dprint_plugin_bn_json.wasm`.

## Tests

`cargo test` runs the unit tests. CI also formats all `data/**/*.json` files of Cataclysm-BN
[v0.13.0](https://github.com/cataclysmbn/Cataclysm-BN/releases/tag/v0.13.0), without `data/names`, and fails if one
byte changes. To run that test on a local checkout:

```sh
BN_DATA=path/to/Cataclysm-BN/data cargo test --release --test bn_data -- --include-ignored
```

## Run the benchmark

1. Open **Actions**, then **bench**, then **Run workflow**.
2. Set `bn_ref` to the Cataclysm-BN branch, tag or commit to compare with.

The workflow builds `json_formatter` from that ref and the plugin from this repository. It formats `data/**/*.json`
(without `data/names`) with both, as committed and minified, and stops if one file is different. Then it times both
with [hyperfine](https://github.com/sharkdp/hyperfine) on the files as committed and writes the table to the job
summary.

## License

[AGPL-3.0-only](LICENSE). The plugin includes dprint-plugin-json, which is under the
[MIT license](licenses/dprint-plugin-json.txt).
