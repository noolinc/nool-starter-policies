#!/usr/bin/env bash
set -euo pipefail

source_dir=$(cd -- "$(dirname -- "$0")" && pwd)
output_file=${1:-"$source_dir/nool_starter.wasm"}
sdk_dir=${NOOL_SDK_DIR:-"$HOME/.nool/sdk"}
if [[ ! -f "$sdk_dir/nool-aram-policy-sdk/Cargo.toml" || ! -f "$sdk_dir/nool-policy-abi/Cargo.toml" ]]; then
    echo "Nool policy SDK missing. Run 'nool admin plugin init --plugin-type policy' with a scaffold name in a scratch directory, or set NOOL_SDK_DIR." >&2
    exit 1
fi
sdk_dir=$(cd -- "$sdk_dir" && pwd)
build_dir=$(mktemp -d)
trap 'rm -rf -- "$build_dir"' EXIT
mkdir "$build_dir/wasm"
cp "$source_dir/Cargo.toml" "$source_dir/build.rs" "$build_dir/wasm/"
if [[ -f "$source_dir/Cargo.lock" ]]; then
    cp "$source_dir/Cargo.lock" "$build_dir/wasm/"
fi
cp -R "$source_dir/src" "$build_dir/wasm/"
cp -R "$source_dir/../starter-policies" "$build_dir/starter-policies"
ln -s "$sdk_dir" "$build_dir/wasm/sdk"
nool admin plugin build "$build_dir/wasm" --out "$build_dir/nool_starter.wasm"
cp "$build_dir/nool_starter.wasm" "$output_file"
