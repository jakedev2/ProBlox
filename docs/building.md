# Building ProBlox

The [v1.1.0 release](https://github.com/jakedev2/ProBlox/releases/tag/v1.1.0) includes the Windows installer. The project also supports building Linux packages from source.

**Prerequisites:**

- Git
- Rust 1.88+
- GTK4, `gtk4-layer-shell` and libadwaita
- clang for VR support (optional; without it ProBlox builds without VR)
- flatpak-builder for building Flatpaks
- curl for building AppImages

**Fetch source:**

```
git clone https://github.com/jakedev2/ProBlox && cd ProBlox
```

**Build directly from source:**

```
cargo build
```

**Build Flatpak:**

```
cd build/flatpak && flatpak-builder --force-clean --user --install-deps-from=flathub --repo=repo --install build-dir org.xylarblox.XylarBlox.yml
```

**Build AppImage:**

```
./build/appimage/build.sh
```

The AppImage is written to `build/appimage/ProBlox-x86_64.AppImage`.

**Build a Debian package (as root in an Ubuntu 24.04 container):**

```
./build/deb/prepare.sh
./build/deb/build.sh
```

The package is written to `build/deb/ProBlox-v<version>-amd64.deb`. `prepare.sh` installs the build dependencies and builds the GTK and libadwaita that the package carries, because Ubuntu 24.04 ships older ones. The package needs glibc 2.39-0ubuntu8.14 or newer; when it is missing, ProBlox offers to update it from the system's repositories.

**Build an RPM package (on Fedora 44 or newer):**

```
./build/rpm/build.sh
```

The package is written to `build/rpm/ProBlox-v<version>-x86_64.rpm`. It needs `rpm-build`, `clang`, `lld`, `gtk4-devel`, `libadwaita-devel`, `libsoup3-devel` and `webkitgtk6.0-devel`.

**Build for Windows (in the CLANG64 terminal of [MSYS2](https://www.msys2.org)):**

Install [Inno Setup 6](https://jrsoftware.org/isinfo.php) in its default directory or put `ISCC.exe` on your PATH.

```
pacman -S mingw-w64-clang-x86_64-{clang,lld,llvm-tools,gtk4,libadwaita,pkgconf,python,rust}
cargo build --release --target x86_64-pc-windows-gnullvm
python build/windows/package.py target/x86_64-pc-windows-gnullvm/release/xylarblox.exe "$MINGW_PREFIX" target/dist/ProBlox-Windows-x64.exe
```

Distribute the installer in `target/dist`. It includes the GTK libraries, schemas, icons and licenses that the launcher needs. The release workflow adds the version to its filename and includes it in `SHA256SUMS`.

**Build an Arch Linux package:**

```
./build/arch/build.sh
```

The package is written to `build/arch/ProBlox-v<version>-x86_64.pkg.tar.zst`. It is made from the last commit and needs `base-devel`, `cargo`, `clang`, `git`, `lld` and the packages listed under `depends` in [the PKGBUILD](../build/arch/PKGBUILD).

**Gentoo:**

See [Compiling everything on Gentoo](gentoo.md).

**Nix:**

Try it without installing:

```sh
nix run github:jakedev2/ProBlox
```

Flake input:

```Nix
{
  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    xylarblox.url = "github:jakedev2/ProBlox";
  };
}
```

```Nix
{
  environment.systemPackages = with pkgs; [
    inputs.xylarblox.packages.${pkgs.stdenv.hostPlatform.system}.xylarblox
  ];
}
```

## Rosemary builds

ProBlox downloads its own build of Rosemary from [rosemary-xbhq](https://github.com/XylarBloxHQ/rosemary-xbhq/releases), for x86-64 and aarch64.

A release is picked up when:

- it's public, and neither a draft nor a prerelease
- its tag looks like `v0.6.2-xbhq.1`
- it has `SHA256SUMS` and `rosemary-steam-tool-<version>-<architecture>.tar.zst` (or `.tar.gz`)

## Translations

The translations live in [XylarBlox.Localization](https://github.com/XylarBloxHQ/XylarBlox.Localization), linked here as `modules/XylarBlox.Localization`. You don't need it to build ProBlox: the finished languages are already in `data/localization`.

After changing a text in the app, run `build/localization.py`. To bring in new translations from Crowdin:

```bash
git submodule update --init --remote modules/XylarBlox.Localization
build/localization.py --sync
```
