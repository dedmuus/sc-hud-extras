# Star Citizen Telemetry Overlay

Our own overlay for Star Citizen, built on the game's telemetry API (the same API that StarDeck uses).
This folder is the project's home: SDK, docs, plans and code all live here.

## What's in this folder

| Path | What it is |
|---|---|
| `starcitizen-sdk-sc-5.0.4/` | The official Star Citizen SDK for game version 5.0.x: API files (protos), Rust crates, mock game server and docs. |
| `starcitizen-sdk-sc-5.0.4/bin/telemetry-viewer.exe` | CIG's sample viewer. Run it with the game open to see every telemetry field live. |
| `docs/telemetry-api-capabilities.md` | What the API can and can't do, the rules we must follow, and feature ideas. |

Live version of the capabilities doc (editable, commentable): https://claude.ai/artifact/Cm6QuV5s1s44zpLnhffUZB

## Status

- 2026-12-20: Mapped what the API can do. Next: pick features and where the overlay lives (over the game, second monitor, or phone/tablet).

## Reference links

- RSI developer docs: https://developers.robertsspaceindustries.com/sc/sdk/5.0.0/telemetry/
- SDK downloads: https://developers.robertsspaceindustries.com/sc/sdk/5.0.0/download/
- SDK source: https://github.com/cig-oss/starcitizen-sdk
- StarDeck (reference app): https://github.com/cig-oss/sc-stardeck-plugin
