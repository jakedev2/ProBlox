<div align="center">

<img src="data/icons/hicolor/256x256/apps/org.xylarblox.XylarBlox.png" alt="ProBlox logo" width="128">

# ProBlox

**Roblox and Roblox Studio on Linux and Windows, with a launcher you'll want to look at.**

[![Release](https://img.shields.io/badge/release-latest-111111?style=for-the-badge)](https://github.com/jakedev2/ProBlox/releases/latest)
[![License](https://img.shields.io/badge/license-GPL--3.0-111111?style=for-the-badge)](LICENSE)
[![Platforms](https://img.shields.io/badge/platforms-Linux%20%7C%20Windows-111111?style=for-the-badge)](#install)
[![Performance](https://img.shields.io/badge/performance-benchmarks-111111?style=for-the-badge)](docs/performance.md)
[![Discord](https://img.shields.io/badge/discord-join-111111?style=for-the-badge&logo=discord&logoColor=white)](https://discord.gg/CQ6Et3Kws7)

[Install](#install) · [Themes](#themes) · [Features](#features) · [Build](docs/building.md) · [Help](#help)

<img src="assets/screenshots/problox-windows.png" alt="ProBlox on Windows" width="720">

</div>

On Linux, ProBlox downloads the macOS Roblox client, keeps it up to date and runs it through [Rosemary](https://github.com/microlift/rosemary). On Windows, it opens the Roblox you already have and adds its own settings, mods and performance options. You press one button and play.

## Install

Download the file for your system from [ProBlox releases](https://github.com/jakedev2/ProBlox/releases). All of them are for x86-64.

| System | File | How to install it |
| --- | --- | --- |
| Fedora 44 or newer | `.rpm` | `sudo dnf install ./ProBlox-v*-x86_64.rpm` |
| Ubuntu 24.04 or newer, Linux Mint 22 or newer | `.deb` | `sudo apt install ./ProBlox-v*-amd64.deb` |
| Arch, CachyOS, EndeavourOS and Manjaro | `.pkg.tar.zst` | `sudo pacman -U ./ProBlox-v*-x86_64.pkg.tar.zst` |
| Linux Mint 21, Ubuntu 22.04 and most other distributions | `.AppImage` | `chmod +x ProBlox-v*.AppImage`, then open it |
| Windows 10 and 11 | `ProBlox-v*-Windows-x64.exe` | Run the installer, then open ProBlox from Start. Needs Roblox from [roblox.com](https://www.roblox.com/download) |
| Linux, by hand | `.tar.gz` | Unpack it and run `bin/xylarblox`. Needs GTK 4.18 and libadwaita 1.9 |

Then start ProBlox and press **Get Roblox**.

**The Windows version is experimental.** [ProBlox on Windows](docs/windows.md) explains how to move from the ZIP version, what the launcher changes and how to remove it.

On Gentoo, you can [compile ProBlox and Rosemary for your own processor](docs/gentoo.md) with one command.

You can also [build it yourself](docs/building.md) as a Flatpak or with Nix.

## Themes

Seven drawn looks everywhere, plus 13 video themes on Linux. The motion pauses while you play and follows your system's reduced animation setting.

<img src="assets/screenshots/themes.webp" alt="The ProBlox themes side by side" width="860">

| Theme | What it looks like |
| --- | --- |
| **Monochrome** | Black and white, with lines that draw themselves in |
| **Mac Tahoe** | Light glass over a gray grid |
| **Noctalia** | Midnight blue with lilac accents |
| **Topo Drift** | Contour lines of a landscape that keeps shifting |
| **White Sakura** | A white tree over misty water, with falling petals |
| **Event Horizon** | A black hole and its spinning disk |
| **Paper Tide** | Layers of gray paper moving like waves |
| **9 video themes** (*Linux*) | Moving 4K wallpapers: Femme Soule, Marin Kitagawa, Weathering with You, 5 Centimeters per Second, Kyojuro Rengoku, Son Goku, Raphtalia, Doctor Doom and Mercedes SL65. The first time, ProBlox opens the video's page on https://github.com/XylarBloxHQ/Community-Themes and picks up your download |
| **Your own video** (*Linux*) | Any MP4, WebM or MKV |

Pick yours in **Settings → General → App theme**. Right below it, **Font → Wide** gives titles and buttons a broader look.

## Features

Most of these work on both systems. The ones marked *Linux* need Rosemary or Linux itself.

**Play**
- Roblox Player and Roblox Studio in one place. On Linux they are installed and updated for you
- Opens Roblox links from your browser, and place files from your file manager (*Linux*)
- Search for a game from Home, paste a link, or jump back into a recent one
- On Windows, hover over a game to preview it and click to play. Press **Ctrl+Shift+O** during play to see CPU usage, memory and session time
- Customize skies, cursors and emote wheels in [Presets](docs/windows.md#presets) on Windows
- Recent servers, with one click to go back
- Several accounts, each with its own sign-in and files, side by side if you like (*Linux*)
- Controllers: see which ones are connected, give Roblox access to them and set a deadzone for sticks that drift (*Linux*)
- VR through OpenXR (*Linux*)

**Tune**
- Performance boost: runs Roblox on your separate graphics card at the fastest power profile, and tells you what it does on your PC (*Linux*)
- FPS cap and graphics API or renderer. Frame pacing and a choice of graphics card on *Linux*
- On Windows: process priority, fewer resources in the background, compressed game files and a check of Windows settings that cost FPS
- FastFlags editor that knows Roblox's allowlist
- Picks the faster renderer by itself: OpenGL on older built-in AMD graphics, Metal through Vulkan elsewhere (*Linux*)
- Gamescope with FSR upscaling: Roblox draws fewer pixels and still fills the screen (*Linux*)
- vkBasalt shaders: sharpening, smoother edges or your own effects (*Linux*)
- MangoHud overlay, Feral GameMode and your own launch wrappers (*Linux*)

**Build**
- Connect Claude Code, Codex, Cursor and other AI tools to Roblox Studio through its MCP server (*Linux*, needs the next Rosemary)

**Make it yours**
- Custom sounds, cursors, fonts and textures. The classic Roblox footsteps and pointers are on *Linux*
- Mods are switched off automatically if they make Roblox crash
- Discord status, playtime counter and system tray

**Stay private** (all optional, in **Settings → Privacy**)
- Hide your personal files from Roblox, which can otherwise see your whole disk (*Linux*)
- Block Roblox's telemetry and crash-report servers, voice chat or any address you choose (*Linux*)
- Cut Roblox off from your keyring, SSH keys and other desktop services, and stop it leaving memory dumps (*Linux*)
- Ask before a website opens Roblox
- Keep no server history, and clean up after every session or sign out (*Linux*)
- Lock ProBlox's folders so other accounts on your computer can't read them (*Linux*)
- Diagnostics archives leave out cookies and join tickets

The [privacy policy](PRIVACY.md) lists every service ProBlox contacts.

## Help

- Ask on [Discord](https://discord.gg/CQ6Et3Kws7).
- Found a bug? Create an archive in **Settings → General** with the diagnostics button and attach it to an [issue](https://github.com/jakedev2/ProBlox/issues).
- Looking for logs or mods? See [where ProBlox keeps its files](docs/files.md).
- Trying the Custom Roblox UI beta? See [what it does and what it can't do](docs/custom-ui.md).

## Code signing policy

Windows release installers are unsigned. See the [code signing policy](docs/windows.md#code-signing-policy).

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) and the [AI usage policy](AI_USAGE_POLICY.md) first, then follow [the build guide](docs/building.md).

Want ProBlox in your language? [Translate it on Crowdin](https://crowdin.com/project/xylarblox), no coding needed.

## Contributors

| | |
| :---: | :---: |
| [<img src="https://github.com/mrmariixx.png?size=96" width="64" alt=""><br>**Mrmariix**](https://github.com/mrmariixx) | [<img src="https://github.com/KingAR1000.png?size=96" width="64" alt=""><br>**KingAR1000**](https://github.com/KingAR1000) |

Translated by:

| Who | Language |
| --- | --- |
| [Benja Notto Contrera (KrossStars)](https://crowdin.com/profile/KrossStars) | Spanish and Argentine Spanish |
| [May&lt;3 (mayonezzexe)](https://crowdin.com/profile/mayonezzexe) | Polish |
| [Ninjas Dibo (ItzMulti)](https://crowdin.com/profile/ItzMulti) | German |
| [Lutz Müller (Horst12309)](https://crowdin.com/profile/Horst12309) | German |
| [Miki ciaoSonoMichi2022 (michitaliano131l)](https://crowdin.com/profile/michitaliano131l) | Italian |
| [Cloaker](https://crowdin.com/profile/Cloaker) | Turkish |

## Credits

- [XylarBlox](https://github.com/XylarBloxHQ/XylarBlox), the upstream launcher ProBlox is forked from
- [Quadra](https://github.com/QuadraHQ/Quadra), the MIT-licensed launcher XylarBlox is based on
- [Rosemary](https://github.com/microlift/rosemary), which runs macOS apps on Linux
- [DLSS5VKLayer](https://github.com/bmitch87/DLSS5VKLayer) by bmitch87, the separate AGPL-3.0 project the experimental DLSS 5 option can turn on. ProBlox doesn't include it, and isn't affiliated with NVIDIA
- [GTK](https://gtk.org) and [libadwaita](https://gnome.pages.gitlab.gnome.org/libadwaita/)

## License

ProBlox is licensed under [GPL-3.0-only](LICENSE). The parts that come from Quadra keep their [MIT license notice](LICENSE-QUADRA).

ProBlox isn't affiliated with or endorsed by Roblox Corporation.
