# Star Citizen Telemetry Overlay

Our own overlay for Star Citizen, built on the game's telemetry API (the same API that StarDeck uses).

Unofficial fan project. Not endorsed by or affiliated with Cloud Imperium Games or Roberts Space Industries. Display only: it never sends game actions.
This folder is the project's home: SDK, docs, plans and code all live here.

## What's in this folder

| Path | What it is |
|---|---|
| `starcitizen-sdk-sc-5.0.4/` | The official Star Citizen SDK for game version 5.0.x: API files (protos), Rust crates, mock game server and docs. |
| `starcitizen-sdk-sc-5.0.4/bin/telemetry-viewer.exe` | CIG's sample viewer. Run it with the game open to see every telemetry field live. |
| `app/` | The overlay app (Tauri 2: Rust in `app/src-tauri`, TypeScript UI in `app/src`). |
| `crates/hud-core/` | Overlay logic without UI: context, quantum timer and latch, passphrase lookup, mock scenario. |
| `crates/sc-*` | SDK crates copied from the SDK, under CIG's licence (see `crates/README.md`). |
| `docs/plan.md` | Decisions and the feature plan. |
| `docs/telemetry-api-capabilities.md` | What the API can and can't do, the rules we must follow, and feature ideas. |

Live version of the capabilities doc (editable, commentable): https://claude.ai/artifact/Cm6QuV5s1s44zpLnhffUZB

## Run it

Easiest: double-click **`Start SC HUD.cmd`** in the project folder (or **`Start SC HUD (mock).cmd`** to try it with a fake game). The first start compiles for a few minutes; later starts take seconds. Keep the black window open while you play; closing it stops the overlay.

From a terminal instead:

Needs Rust (MSVC toolchain), Node.js and `protoc` on PATH (`winget install --id Google.Protobuf -e`).

```powershell
cd app
npm install
npm run app:mock   # fake game: a scripted quantum jump where you leave the seat mid-travel
npm run app        # with Star Citizen running
```

In the game: Options > Comms, FOIP, VR & Head Tracking > Game Telemetry = Yes, and run in **borderless windowed** mode (exclusive fullscreen hides overlays). The passphrase is read from the game profile automatically; paste it in Settings only if that fails.

- **Numpad 0**: interact mode. The mouse moves onto the overlay so you can drag panels. Press again (or click Done) to return to the game.
- **Numpad 1**: hide or show the whole overlay.
- **Numpad 2–7**: minimal mode, alert-only, hauling mode, notes, tick the next note, streamer mode.
- The hotkeys work while the game is in front (a keyboard hook that only watches these keys; turn it off in Settings). The game doesn't receive these keys while the overlay runs, so move any game binds off them.
- Tray icon: Settings (hotkeys, passphrase, game folder, opacity), reset panel positions, reconnect, quit.

UEX prices: the app has one built-in UEX token. Builders put it in `app/src-tauri/uex-token.txt` (git ignores it) or the `UEX_TOKEN` environment variable; without one, UEX prices are unavailable.

Checks: `cargo test --workspace` and `cargo clippy --workspace --all-targets` from this folder.

## Status

- 2026-12-20: Milestone 1 built: overlay window, hotkeys, tray, settings, quantum panel, on-foot QT timer and arrival banner, tested against the mock.
- 2026-12-20: Mapped what the API can do. Next: pick features and where the overlay lives (over the game, second monitor, or phone/tablet).

## Reference links

- RSI developer docs: https://developers.robertsspaceindustries.com/sc/sdk/5.0.0/telemetry/
- SDK downloads: https://developers.robertsspaceindustries.com/sc/sdk/5.0.0/download/
- SDK source: https://github.com/cig-oss/starcitizen-sdk
- StarDeck (reference app): https://github.com/cig-oss/sc-stardeck-plugin
