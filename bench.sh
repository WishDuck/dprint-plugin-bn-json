#!/usr/bin/env bash
# Compares tools/format/json_formatter with this plugin on data/**/*.json, without data/names.
# 1. Checks that both write the same bytes, for the files as committed and for minified copies.
# 2. Times both with hyperfine on the files as committed.
# Usage, from a Cataclysm-BN checkout: bench.sh <json_formatter> <plugin.wasm> [hyperfine options...]
set -euo pipefail

jf=$(realpath "$1")
export jf
wasm=$(realpath "$2")
shift 2
# The work directory stays after the run: about 200 MB. Delete it after a local run.
work=$(mktemp -d)
echo "work=$work"

# Input sets: "orig" is data as committed (already formatted), "min" is every file minified by jq.
while IFS= read -r -d '' f; do
    mkdir -p "$work/orig/${f%/*}" "$work/min/${f%/*}"
    cp "$f" "$work/orig/$f"
    jq -c . "$f" > "$work/min/$f"
done < <(find data -name '*.json' -not -path 'data/names/*' -print0)
echo "files=$(find "$work/orig" -name '*.json' | wc -l) nproc=$(nproc)"

# Copies input set $1 to $work/$2 with a dprint.json that uses the plugin.
copy() {
    cp -r "$work/$1" "$work/$2"
    printf '{ "includes": ["data/**/*.json"], "plugins": ["%s"] }\n' "$wasm" > "$work/$2/dprint.json"
}

# The loop of build-scripts/format-json.sh: one process per file. Exit 1 means the file was rewritten.
jf_seq() {
    local f rc
    while IFS= read -r -d '' f; do
        rc=0
        "$jf" "$f" > /dev/null || rc=$?
        if ((rc > 1)); then
            echo "json_formatter failed on $f" >&2
            return 1
        fi
    done < <(find data -name '*.json' -print0)
}
export -f jf_seq

for set in orig min; do
    copy "$set" "jf-$set"
    copy "$set" "dprint-$set"
    (cd "$work/jf-$set" && jf_seq)
    (cd "$work/dprint-$set" && dprint fmt --incremental=false > /dev/null)
    if ! diff -r -x dprint.json "$work/jf-$set/data" "$work/dprint-$set/data" > "$work/diff-$set.txt"; then
        echo "MISMATCH set=$set files=$(grep -c '^diff ' "$work/diff-$set.txt")"
        head -50 "$work/diff-$set.txt"
        exit 1
    fi
    echo "IDENTICAL set=$set"
done

# The files as committed, with a dprint.json.
cd "$work/dprint-orig"
cpus=$(nproc)
fmt="dprint fmt --incremental=false > /dev/null"
hyperfine --shell=bash "$@" \
    -n "json_formatter, one process per file" "jf_seq" \
    -n "json_formatter, $cpus processes" \
    "find data -name '*.json' -print0 | xargs -0 -n 1 -P $cpus \"\$jf\" > /dev/null || true" \
    -n "dprint, 1 thread" "DPRINT_MAX_THREADS=1 $fmt" \
    -n "dprint, $cpus threads" "$fmt" \
    -n "dprint, $cpus threads, empty plugin cache" "DPRINT_CACHE_DIR=\$(mktemp -d -p '$work') $fmt"
