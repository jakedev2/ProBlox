# Privacy

ProBlox has no accounts, no analytics and no servers of its own. Your settings, server history and logs stay on your computer.

Like any program that goes online, it shows your IP address to the services it contacts. These are the ones it uses and why.

| Service | When | What it receives |
| --- | --- | --- |
| GitHub | When ProBlox starts, and when you look for updates | A request for the list of releases |
| Roblox | When ProBlox starts | A request for the list of FastFlags it allows |
| Roblox | When you join a game, for your recent servers or your Discord status. Turn on **Don't remember servers** and leave Discord off to avoid it | The ID of the game, to get its name and picture |
| Roblox | On Linux, when you use the search box on **Home** | What you type there, and the IDs of the games it shows, to get their pictures. A link you paste is not sent until you open it |
| Roblox and its image servers | On Windows, when you browse **Home** or submit a search | A request for public catalog categories, public game IDs for artwork and details, and search terms you submit. Catalog and search requests use a fresh random session ID and no account cookies. **Don't remember servers** hides Recently Played and skips history-based lookups |
| Roblox and its image servers | On Windows, when you open **Favorites** | Public IDs of your saved games for artwork and player counts. ProBlox stores the list of titles and IDs locally. Starring a game does not change your Roblox account |
| Roblox and its image servers | On Windows, if you choose **Load from PC** | Public game IDs for names, artwork and player counts. ProBlox reads game joins from local Player logs, which can include other Roblox accounts using this Windows profile. Log contents and join times stay on this PC. Imported history lasts until you clear it or quit the app. **Don't remember servers** disables this feature |
| RoValra (apis.rovalra.com) | On Linux, when you open the **Servers** page, at most once a day | A request for the list of regions |
| RoValra (apis.rovalra.com) | On Linux, only with a **Server region** chosen, when you start a game from the **Servers** page | The ID of the game and the region, never your account |
| ipinfo.io | Only with **Tell me where the server is** on | The address of the game server |
| Discord | Only with **Show ProBlox on Discord** on | What your status shows, passed to the Discord app on your computer |

On Linux, ProBlox also downloads Roblox from Roblox and Rosemary from GitHub. If you use the account features, it talks to roblox.com with your session.

Roblox itself is a separate program with its own [privacy policy](https://www.roblox.com/info/privacy). GitHub, [ipinfo.io](https://ipinfo.io/privacy-policy) and [Discord](https://discord.com/privacy) have theirs too.

Diagnostics archives are only saved on your computer. They leave out cookies and join tickets, and nobody receives one unless you send it.
