# Other community tools we can learn from

Checked 2026-12-20. Licences are from each repo's LICENSE file. If we copy code from an MIT or Apache project, we must keep its copyright notice in our credits.

| Project | Licence | What's worth borrowing |
|---|---|---|
| [MRiediger/sc-cargoplan](https://github.com/MRiediger/sc-cargoplan) | MIT | Cargo load plan: one colour per destination, which rack each crate goes in, cargo grids for 109 ships taken from the game files. F3 on a contract reads it from the screen. Marks deliveries loaded, then delivered. Ranks loops by aUEC per hour. Click-through overlay. |
| [thilafa/BCA](https://github.com/thilafa/BCA) | MIT | Orders the stops of several contracts into the best route (3D map), a hold plan for each stop, a live manifest with earnings, and a second screen in the browser on any phone or tablet. |
| [T3SoD/NexusApp](https://github.com/T3SoD/NexusApp) | MIT | Reads `Game.log` so accepted hauling contracts appear automatically, merged into collect and deliver stops for each location. Has OCR contract parsing (regexes for "Deliver x/y SCU of ... to ..."), a refinery timer, and a ghost-mode icon rail overlay. |
| [fishtaco7/citizen-assistant](https://github.com/fishtaco7/citizen-assistant) | MIT | Hauling planner, a notes scratchpad that survives a restart, an inventory from the game log, and hiding the overlay from screen capture (`WDA_EXCLUDEFROMCAPTURE`). |
| [GrakePch/star-big-title](https://github.com/GrakePch/star-big-title) | MIT | Uses the **telemetry API**: a cinematic location title that appears when you arrive somewhere new. |
| [ArkanisCorporation/ArkanisOverlay](https://github.com/ArkanisCorporation/ArkanisOverlay) | PolyForm Noncommercial | In-game search plus UEX trade data. Ideas only, not code (different licence). |
| [TechnoTroglodtye/Star-Citizen-Pyro-Router](https://github.com/TechnoTroglodtye/Star-Citizen-Pyro-Router) | MIT | A route solver over 3D coordinates for stacked hauling missions. |
| UEX Corp API (uexcorp.space) | Their own terms (not checked yet) | Community commodity prices and trade routes. Most of the trade tools above use it. |

## Data sources beyond telemetry

- **`Game.log`** (a plain text file the game writes): accepted contracts, location changes, kills. Many tools read it. It isn't part of the official telemetry API, so it is less stable and can change with any patch.
- **OCR on a hotkey:** the player presses a key on the contract screen and the tool reads the text.
- **UEX API:** commodity prices and routes. This needs internet, so it must be off by default.
