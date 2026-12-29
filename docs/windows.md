# XylarBlox on Windows

XylarBlox supports 64-bit Windows 10 and 11. **The Windows version is experimental.** Download `XylarBlox-v<version>-Windows-x64.exe` from [ProBlox releases](https://github.com/jakedev2/ProBlox/releases).

It opens the Roblox you installed from [roblox.com](https://www.roblox.com/download) and adds FastFlags, mods, performance options and recent servers. It doesn't replace or change Roblox's own programs, and it doesn't work with the Roblox from the Microsoft Store.

## Install

Run the installer and open **XylarBlox** from Start. It installs the launcher and GTK runtime under `%LOCALAPPDATA%\Programs\ProBlox` for your account without administrator rights. To update, close the launcher, including its tray icon, and run the new installer.

If you used the old ZIP, turn off Roblox link handling in the old launcher and close it before installing. Turn link handling back on in the installed app if you want it. Both versions use the same settings. You can then remove the old unpacked folder.

## What it changes in Windows

XylarBlox only changes your own user account, and only these things:

| What | When | How to undo it |
| --- | --- | --- |
| The graphics card Windows picks for Roblox | **Performance boost**, on by default. A choice you already made stays | Turn it off |
| Roblox's priority and power saving, until Roblox closes | **Performance boost** and the options below it | Turn them off |
| The Windows power plan, until Roblox closes | Only with **High performance while playing** on | It goes back by itself |
| Which program opens Roblox links | Only with **Handle Roblox links** or **Handle Roblox Studio links** on | Turn it off, and the links go back to the program that had them |
| Files in Roblox's folder: FastFlags, mods and compression | When you use those options | Turn them off |

## Remove it

1. In XylarBlox, turn off the options in the table that you used.
2. Close XylarBlox, also from the tray.
3. Uninstall **XylarBlox** from Windows Settings → Apps.
4. To delete your settings and history too, delete `%LOCALAPPDATA%\xylarblox`.

## Code signing policy

The [release workflow](../.github/workflows/release.yml) publishes unsigned Windows installers. Windows may warn you that it doesn't know the publisher. Compare the output of `Get-FileHash .\XylarBlox-v*-Windows-x64.exe` in PowerShell with the matching entry in the release's `SHA256SUMS`.

The [Windows workflow](../.github/workflows/windows.yml) also supports manual signing with a configured SignPath project. See the [privacy policy](../PRIVACY.md).
