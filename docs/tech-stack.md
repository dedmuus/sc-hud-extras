# Tech stack and tools

Checked 2026-12-20 against the current Tauri 2 docs (via Context7) and the Telemetry Viewer in SDK 5.0.4.

## Stack: the same as CIG's Telemetry Viewer

| Part | Choice | Why |
|---|---|---|
| App shell | **Tauri 2** (Rust + system WebView2) | Light native app; the Viewer already proves it works with the telemetry API. |
| Game connection | SDK crates `sc-telemetry-proto`, `sc-telemetry-client`, `sc-field-catalog` + `tonic` 0.14, `tokio` | Official client: connects, reconnects, parses frames. Copied into our repo like StarDeck does. |
| UI | TypeScript + Vite 7 + Tailwind 4 (same as the Viewer), SVG/CSS for the HUD look | HUD styling (glow, rings, tapes) is easy in CSS/SVG, and the same UI can be served to a phone. |
| Testing without the game | `sc-telemetry-mock` from the SDK | Fake game server with sample frames. |

## How each feature maps to a real API

| Feature | How |
|---|---|
| Transparent overlay on top | `WebviewWindowBuilder.transparent(true)`, `.always_on_top(true)`, `.skip_taskbar(true)`, `.decorations(false)` |
| Click-through / interact hotkey | `WebviewWindow::set_ignore_cursor_events(true/false)` toggled by a hotkey |
| Hotkeys (interact, hide-all, hauling mode, tick item) | `tauri-plugin-global-shortcut` |
| Start with Windows (tray, waits for the game) | `tauri-plugin-autostart` + a tray icon; detect `StarCitizen.exe` with the `sysinfo` crate |
| One copy running only | `tauri-plugin-single-instance` |
| Saved layouts, colours, settings | `tauri-plugin-store` (JSON file in the user's app data) |
| Hide from OBS / screenshots (streamer mode) | Win32 `SetWindowDisplayAffinity(WDA_EXCLUDEFROMCAPTURE)` via the `windows` crate |
| Passphrase auto-read | Read the game profile's `attributes.xml` (StarDeck's `game_install.rs` shows how) |
| Phone companion | Small local web server in the Rust side (for example `axum`) serving the same UI; off by default, PIN pairing |
| UEX prices | HTTP only after the player says yes to internet access |
| `Game.log` contracts | Tail the log file (NexusApp/BCA approach) |

## Git

- One Git repo at the root of `C:\ai app by me\Star Citizen Telemetry app`.
- `.gitignore`: `target/`, `node_modules/`, `dist/`, `starcitizen-sdk-sc-5.0.4/bin/`, the SDK zip, local settings.
- Small commits per feature; `main` stays working.
- Optional: a **private** GitHub repo as a backup (Moose to decide).
- Before release: keep CIG's licence and notices, name it as an unofficial project, no CIG art.

## Tools Claude uses while building

- **Context7** to check current docs before using any library API.
- **The code-review skill** on each feature before it's committed.
- **The mock server** to run and test without the game; Moose tests in game.
- A **Remote Control session** on Moose's PC to run `git`, `cargo` and `npm` in the project folder (needs Rust, Node.js and Git installed; the first step checks them).
