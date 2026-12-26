#!/usr/bin/env bash
set -euo pipefail

source_dir=$(cd -- "$(dirname -- "$0")" && pwd)
crate_dir=$source_dir
artifact=nool_starter
if [[ ${1:-} == --governance ]]; then
    crate_dir="$source_dir/governance"
    artifact=nool_change_governance
    shift
    profile="$crate_dir/profiles/default.toml"
    if [[ ${1:-} == --config ]]; then
        if [[ $# -lt 2 || ! -f $2 ]]; then
            echo "Usage: bash wasm/build.sh --governance --config <profile.toml> [output.wasm]" >&2
            exit 2
        fi
        profile=$2
        shift 2
    fi
fi
output_file=${1:-"$crate_dir/$artifact.wasm"}
sdk_dir=${NOOL_SDK_DIR:-"$HOME/.nool/sdk"}
if [[ ! -f "$sdk_dir/nool-aram-policy-sdk/Cargo.toml" || ! -f "$sdk_dir/nool-policy-abi/Cargo.toml" ]]; then
    echo "Nool policy SDK missing. Run 'nool admin plugin init --plugin-type policy' with a scaffold name in a scratch directory, or set NOOL_SDK_DIR." >&2
    exit 1
fi
sdk_dir=$(cd -- "$sdk_dir" && pwd)
build_dir=$(mktemp -d)
trap 'rm -rf -- "$build_dir"' EXIT
mkdir "$build_dir/wasm"
cp "$crate_dir/Cargo.toml" "$build_dir/wasm/"
if [[ -f "$crate_dir/build.rs" ]]; then
    cp "$crate_dir/build.rs" "$build_dir/wasm/"
    if [[ $artifact == nool_change_governance ]]; then
        cp "$profile" "$build_dir/wasm/policy.toml"
        cp "$crate_dir/profiles/default.toml" "$build_dir/wasm/default.toml"
    else
        cp -R "$source_dir/../starter-policies" "$build_dir/starter-policies"
    fi
fi
if [[ -f "$crate_dir/Cargo.lock" ]]; then
    cp "$crate_dir/Cargo.lock" "$build_dir/wasm/"
fi
cp -R "$crate_dir/src" "$build_dir/wasm/"
ln -s "$sdk_dir" "$build_dir/wasm/sdk"
if [[ ${NOOL_POLICY_RUN_TESTS:-} == 1 ]]; then
    cargo test --manifest-path "$build_dir/wasm/Cargo.toml"
fi
nool admin plugin build "$build_dir/wasm" --out "$build_dir/$artifact.wasm"
cp "$build_dir/$artifact.wasm" "$output_file"
