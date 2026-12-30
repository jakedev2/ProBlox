# ProBlox on Windows

ProBlox supports 64-bit Windows 10 and 11. **The Windows version is experimental.** Download `ProBlox-v<version>-Windows-x64.exe` from [ProBlox releases](https://github.com/jakedev2/ProBlox/releases).

It opens the Roblox you installed from [roblox.com](https://www.roblox.com/download) and adds FastFlags, mods, performance options and recent servers. It doesn't replace or change Roblox's own programs, and it doesn't work with the Roblox from the Microsoft Store.

## Install

Run the installer and open **ProBlox** from Start. It installs the launcher and GTK runtime under `%LOCALAPPDATA%\Programs\ProBlox` for your account without administrator rights. To update, close the launcher, including its tray icon, and run the new installer.

If you used the old ZIP, turn off Roblox link handling in the old launcher and close it before installing. Turn link handling back on in the installed app if you want it. Both versions use the same settings. You can then remove the old unpacked folder.

## Find and play a game

On **Home**, point at a game to preview its artwork. Click its card or select **Play** to join in Roblox Player. Use **Open Roblox** for the regular player menu. You can also type a game name, paste a Roblox game or server link, or enter a place ID and press **Enter**. Clear the search box to go back.

**Recently Played** shows games you joined through ProBlox on this PC, newest first. Pinning a game on **Servers** does not change its position here. Turn on **Settings → Privacy → Don't remember servers** to hide this section and stop recording new joins. **Forget all** on **Servers** clears recent activity, including activity for pinned games.

Select **Load from PC** beside **Recently Played** to include games launched outside ProBlox. ProBlox checks the latest Roblox Player logs for this Windows user and merges up to 50 games by join time. This can include multiple Roblox accounts on a shared Windows profile. Games played on other devices or missing from the logs won't appear. **Clear PC games** removes imported entries from Home without deleting any logs. Quitting ProBlox also clears the import.

Scroll down to browse **Discover** and the public categories available from Roblox. Mouse wheel scrolling eases to a stop when animations are enabled. Select a section heading to collapse it or open it again. **Show all** expands a row into a grid, and **Show less** returns it to one row. ProBlox keeps these choices while the app stays open. If Roblox is unavailable, local history and built-in picks still work as a list.

Select the star on a game card or next to **Play** to save it. Choose **★ Favorites** to see saved games, newest first. Click the filter again to return to Discover. Click a filled star to remove a game. Favorites stay on this computer and are saved independently of recent servers.

## Presets

Open **Presets** and choose a card in each row. A check marks your selection. Relaunch Roblox through ProBlox to apply it. **Default** restores that section on the next launch. **Reset all** also clears the separate floating cursor. Launch once with the defaults before uninstalling if you want the original artwork back.

* **Skies** includes Aurora and Sunset. To use your own sky, choose a folder containing six square images named `bk`, `dn`, `ft`, `lf`, `rt` and `up`. ProBlox accepts PNG, JPG and DXT1 DDS or TEX files. The `sky512_` prefix also works.
* **Cursors** includes a dot and a purple crosshair. Import a PNG for your own pointer, or use **Floating cursor** for a separate pointer when hovering away from a target.
* **Emote wheels** includes Glacier and Prism. Import a transparent square PNG to customize the radial menu artwork.

Keep imported files in place. ProBlox remembers their paths and reads them when launching the player. Games with their own skies, pointers or menus can override local textures. Files in your custom modifications folder take priority over the cursor and wheel presets.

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

The v1.0.0 Windows installer is unsigned. Windows may warn you that it doesn't know the publisher. Compare the output of `Get-FileHash .\ProBlox-v1.0.0-Windows-x64.exe` in PowerShell with **Installer SHA-256** in the [release notes](https://github.com/jakedev2/ProBlox/releases/tag/v1.0.0). If the values differ, do not run the file.

The [Windows workflow](../.github/workflows/windows.yml) also supports manual signing with a configured SignPath project. See the [privacy policy](../PRIVACY.md).
