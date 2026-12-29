#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(realpath "$0")")"

project="$(realpath ../..)"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$project/Cargo.toml" | head -n1)"
staging="$(mktemp -d)"
packager="$(sed -n 's/^# Maintainer: //p' PKGBUILD)"
trap 'rm -rf "$staging"' EXIT

sed "s/^pkgver=.*/pkgver=$version/" PKGBUILD > "$staging/PKGBUILD"
git -C "$project" archive --prefix="ProBlox-$version/" \
    -o "$staging/xylarblox-$version.tar.gz" HEAD

(cd "$staging" && PKGDEST="$staging" PKGEXT=.pkg.tar.zst PACKAGER="$packager" \
    makepkg --nodeps --noconfirm)
cp "$staging/xylarblox-$version"-*.pkg.tar.zst "ProBlox-v$version-x86_64.pkg.tar.zst"
