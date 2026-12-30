<div align="center">

<img src="data/icons/hicolor/256x256/apps/org.xylarblox.XylarBlox.png" alt="ProBlox logo" width="128">

# ProBlox

**An open-source launcher for Roblox Player and Studio on Windows and Linux.**

[![Download ProBlox v1.0.0 for Windows x64](https://img.shields.io/badge/Download-Windows_x64_·_v1.0.0-111111?style=for-the-badge)](https://github.com/jakedev2/ProBlox/releases/download/v1.0.0/ProBlox-v1.0.0-Windows-x64.exe)
[![License](https://img.shields.io/badge/license-GPL--3.0-111111?style=for-the-badge)](LICENSE)
[![Release notes](https://img.shields.io/badge/Release-Notes-111111?style=for-the-badge)](https://github.com/jakedev2/ProBlox/releases/tag/v1.0.0)

[Install](#install) · [Features](#features) · [Themes](#themes) · [Privacy](#privacy) · [Build](docs/building.md) · [Help](#help)

<img src="assets/screenshots/problox-windows.png" alt="ProBlox Home on Windows showing game previews, favorite stars and the Play button" width="860">

</div>

## Install

### Windows 10 and 11 · x64

1. Install [Roblox Player from roblox.com](https://www.roblox.com/download). ProBlox launches the desktop player. The Microsoft Store edition is unsupported.
2. [Download ProBlox v1.0.0 for Windows](https://github.com/jakedev2/ProBlox/releases/download/v1.0.0/ProBlox-v1.0.0-Windows-x64.exe). The single EXE includes the launcher and GTK runtime. If you're updating, quit ProBlox from the system tray first.
3. Run the installer and open **ProBlox** from Start. On **Home**, hover over a game to preview it, then click its card or **Play**.

The installer is unsigned. Windows may show an unknown publisher warning. [Verify your download](#verify-the-windows-installer) or read the [Windows guide](docs/windows.md) for migration and uninstall instructions.

### Linux

The v1.0.0 release includes a Windows installer only. On Linux, [build from source, Flatpak or Nix](docs/building.md) or follow the [Gentoo guide](docs/gentoo.md). Open ProBlox and select **Get Roblox**. ProBlox runs the macOS client through [Rosemary](https://github.com/microlift/rosemary).

## Features

### Windows quick start

The latest source build adds a smooth-scrolling catalog. **Recently Played** lists games joined through ProBlox on this PC, newest first. Choose [Load from PC](docs/windows.md#find-and-play-a-game) to include games found in this Windows user's Roblox Player logs for the current session. Scroll for public Roblox categories, click a heading to collapse or reopen it, or choose **Show all** to see a full grid. These changes are newer than the v1.0.0 installer.

| To do this | In ProBlox |
| --- | --- |
| Find a game | Search by name on **Home**, enter a place ID or paste a Roblox link. |
| Save a favorite | Click the star on a card or beside **Play**. Open **Favorites** to see saved games, newest first. Click a gold star to remove one. |
| Change your look | Choose a sky, cursor and emote wheel in [Presets](docs/windows.md#presets). Relaunch Roblox through ProBlox to apply them. Games can override these textures. |
| Check performance | Press **Ctrl+Shift+O** while playing to show CPU usage, memory and session time. Use windowed or borderless mode if fullscreen hides the [overlay](docs/windows.md#game-overlay). |
| Return to a server | Open **Servers** to revisit recent games or pin one for later. |

### More features

Most of these work on both systems. The ones marked *Linux* need Rosemary or Linux itself.

**Play**
- Roblox Player and Roblox Studio in one place. On Linux they are installed and updated for you
- Opens Roblox links from your browser, and place files from your file manager (*Linux*)
- Search for a game from Home, paste a link, or jump back into a recent one
- Recent servers, with one click to go back
- Several accounts, each with its own sign-in and files, side by side if you like (*Linux*)
- Controllers: see which ones are connected, give Roblox access to them and set a deadzone for sticks that drift (*Linux*)
- VR through OpenXR (*Linux*)

**Tune** · [Performance benchmarks](docs/performance.md)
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

## Themes

Choose from seven animated themes on both platforms. Linux also supports video backgrounds. The motion pauses while you play and follows your system's reduced animation setting.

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
| **Video themes** (*Linux*) | Moving 4K wallpapers: Femme Soule, Marin Kitagawa, Weathering with You, 5 Centimeters per Second, Kyojuro Rengoku, Son Goku, Raphtalia, Doctor Doom and Mercedes SL65. The first time, ProBlox opens the video's page on https://github.com/XylarBloxHQ/Community-Themes and picks up your download |
| **Your own video** (*Linux*) | Any MP4, WebM or MKV |

Pick yours in **Settings → General → App theme**. Right below it, **Font → Wide** gives titles and buttons a broader look.

## Privacy

ProBlox has no analytics service or ProBlox account. Your settings, favorites, server history and logs stay on your computer. Windows favorites are separate from your Roblox account.

- **Roblox** receives submitted searches and game IDs for artwork, game details and player counts. Opening **Favorites** requests details for your saved games. ProBlox also checks Roblox's FastFlag allowlist.
- **GitHub** receives update checks at startup and when you check manually.
- **Optional integrations** can share your activity with Discord or send a game server's IP address to ipinfo.io for a location lookup. Both are off by default.

To stop saving new servers, enable **Settings → Privacy → Don't remember servers**. To clear existing history, choose **Forget all** on **Servers**. Favorites are managed separately.

On Linux, **Settings → Privacy** also lets you limit Roblox's access to personal files, block telemetry and crash-report servers, and clean up after playing. These controls depend on the Linux runtime.

See the [privacy policy](PRIVACY.md) for other connections, including Linux services. Roblox Player has its own [privacy policy](https://www.roblox.com/info/privacy).

## Verify the Windows installer

Open PowerShell in the folder where you saved the EXE and run this command.

```powershell
Get-FileHash .\ProBlox-v1.0.0-Windows-x64.exe -Algorithm SHA256
```

Compare the hash with **Installer SHA-256** in the [v1.0.0 release notes](https://github.com/jakedev2/ProBlox/releases/tag/v1.0.0). If the values differ, do not run the file.

[Windows Defender scanned the v1.0.0 installer and installed files](https://github.com/jakedev2/ProBlox/actions/runs/52611962313) and reported no threats. A clean scan cannot guarantee safety.

## Help

- Ask on [Discord](https://discord.gg/CQ6Et3Kws7).
- [Report a bug](https://github.com/jakedev2/ProBlox/issues) with your ProBlox version, operating system and steps to reproduce it. If you include a diagnostics archive from **Settings → General**, review it before posting it publicly.
- Looking for logs or mods? See [where ProBlox keeps its files](docs/files.md).
- Trying the Custom Roblox UI beta? See [what it does and what it can't do](docs/custom-ui.md).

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
