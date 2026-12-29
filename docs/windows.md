# ProBlox on Windows

ProBlox supports 64-bit Windows 10 and 11. **The Windows version is experimental.** Download `ProBlox-v<version>-Windows-x64.exe` from [ProBlox releases](https://github.com/jakedev2/ProBlox/releases).

It opens the Roblox you installed from [roblox.com](https://www.roblox.com/download) and adds FastFlags, mods, performance options and recent servers. It doesn't replace or change Roblox's own programs, and it doesn't work with the Roblox from the Microsoft Store.

## Install

Run the installer and open **ProBlox** from Start. It installs the launcher and GTK runtime under `%LOCALAPPDATA%\Programs\ProBlox` for your account without administrator rights. To update, close the launcher, including its tray icon, and run the new installer.

If you used the old ZIP, turn off Roblox link handling in the old launcher and close it before installing. Turn link handling back on in the installed app if you want it. Both versions use the same settings. You can then remove the old unpacked folder.

## Find and play a game

On **Home**, point at a game to preview its artwork. Click its card or select **Play** to join in Roblox Player. Use **Open Roblox** for the regular player menu. You can also type a game name, paste a Roblox game or server link, or enter a place ID and press **Enter**. Clear the search box to go back.

ProBlox puts up to six games from your local server history first, with pinned games at the front. **Don't remember servers** hides this history. The remaining cards are featured games. Artwork, creators and player counts come from Roblox when available.

## Game overlay

Press **Ctrl+Shift+O** while Roblox Player is running to show or hide the overlay. You can also select **Overlay** on Home to preview it or open it if another program uses the shortcut. The shortcut is active across Windows during the session.

**Overview** shows Roblox CPU usage across all processors, working memory and elapsed session time. A dash means a reading is unavailable. Use **Settings** to pick a corner or hide the clock or CPU graph. Drag the header to move the panel or use its arrows to switch to compact view.

The overlay runs in a separate always-on-top window. Use windowed or borderless mode if exclusive fullscreen hides it. It closes when the player exits.

## What it changes in Windows

ProBlox only changes your own user account, and only these things:

| What | When | How to undo it |
| --- | --- | --- |
| The graphics card Windows picks for Roblox | **Performance boost**, on by default. A choice you already made stays | Turn it off |
| Roblox's priority and power saving, until Roblox closes | **Performance boost** and the options below it | Turn them off |
| The Windows power plan, until Roblox closes | Only with **High performance while playing** on | It goes back by itself |
| Which program opens Roblox links | Only with **Handle Roblox links** or **Handle Roblox Studio links** on | Turn it off, and the links go back to the program that had them |
| Files in Roblox's folder: FastFlags, mods and compression | When you use those options | Turn them off |

## Remove it

1. In ProBlox, turn off the options in the table that you used.
2. Close ProBlox, also from the tray.
3. Uninstall **ProBlox** from Windows Settings → Apps.
4. To delete your settings and history too, delete `%LOCALAPPDATA%\xylarblox`.

## Code signing policy

The [release workflow](../.github/workflows/release.yml) publishes unsigned Windows installers. Windows may warn you that it doesn't know the publisher. Compare the output of `Get-FileHash .\ProBlox-v*-Windows-x64.exe` in PowerShell with the matching entry in the release's `SHA256SUMS`.

The [Windows workflow](../.github/workflows/windows.yml) also supports manual signing with a configured SignPath project. See the [privacy policy](../PRIVACY.md).
