#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(realpath "$0")")"

project="$(realpath ../..)"
target="${CARGO_TARGET_DIR:-$project/target}"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$project/Cargo.toml" | head -n1)"
staging="$(mktemp -d)"
trap 'rm -rf "$staging"' EXIT

(cd "$project" && cargo build --release --locked --workspace)

rpmbuild -bb xylarblox.spec \
    --define "_topdir $staging" \
    --define "xylarblox_version $version" \
    --define "project $project" \
    --define "binaries $target/release"

cp "$staging"/RPMS/x86_64/xylarblox-*.rpm "ProBlox-v$version-x86_64.rpm"
