#!/bin/sh
# Link a small consumer against the crate and use its public API in WebAssembly.
set -eu
cd "$(dirname "$0")/../.."
target=wasm32-unknown-unknown
build_dir=${CARGO_TARGET_DIR:-target}
if [ -z "${AR_wasm32_unknown_unknown:-}" ]; then
    if command -v llvm-ar >/dev/null 2>&1; then
        AR_wasm32_unknown_unknown=llvm-ar
    else
        sysroot=$(rustc --print sysroot)
        host=$(rustc -vV | sed -n 's/^host: //p')
        rustup_llvm_ar="$sysroot/lib/rustlib/$host/bin/llvm-ar"
        if [ -f "$rustup_llvm_ar" ] && [ -x "$rustup_llvm_ar" ]; then
            AR_wasm32_unknown_unknown=$rustup_llvm_ar
        else
            AR_wasm32_unknown_unknown=llvm-ar
        fi
    fi
fi
export AR_wasm32_unknown_unknown
if ! command -v "$AR_wasm32_unknown_unknown" >/dev/null 2>&1 && ! { [ -f "$AR_wasm32_unknown_unknown" ] && [ -x "$AR_wasm32_unknown_unknown" ]; }; then
    echo 'Set AR_wasm32_unknown_unknown to the path to llvm-ar (or install the rustup llvm-tools component).' >&2
    exit 1
fi
cargo fetch --locked --target "$target"
scratch=$(mktemp -d)
trap 'rm -rf "$scratch"' EXIT
ln -s "$PWD" "$scratch/fel-core"
cp Cargo.lock conformance/cel/wasm_consumer.rs "$scratch/"
cat > "$scratch/Cargo.toml" <<'TOML'
[package]
name = "fel-source-wasm-check"
version = "0.0.0"
edition = "2024"
[lib]
path = "wasm_consumer.rs"
crate-type = ["cdylib"]
[dependencies]
fel-core = { path = "fel-core", features = ["cel-bridge"] }
TOML
cargo build --offline --manifest-path "$scratch/Cargo.toml" --target "$target" --target-dir "$build_dir"
node --input-type=module - "$build_dir/$target/debug/fel_source_wasm_check.wasm" <<'JS'
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]));
assert.equal(instance.exports.check_source_round_trip(), 1);
JS
