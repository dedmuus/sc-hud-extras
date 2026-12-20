# Build progress

Kept up to date after every commit, so a new session can pick up from here.
Read `docs/plan.md` (decisions, anti-cheat hard rule) first.

## How to work in this repo

- Local git only, no remote, never push. Small commits on `main`.
- `protoc` is needed: `PROTOC` = the winget path (`%LOCALAPPDATA%\Microsoft\WinGet\Packages\Google.Protobuf_*\bin\protoc.exe`) or a new shell with it on PATH.
- Build checks from the repo root: `cargo test --workspace`, `cargo clippy --workspace --all-targets` (must stay clean), and `npm run build` in `app/` (runs `tsc`).
- If an overlay instance is running (Moose may leave one open), its exe is locked: build into another dir with `CARGO_TARGET_DIR=target/claude`.
- Never stop processes you didn't start.
- Mock: `npm run app:mock` in `app/`; `--settings` opens the settings window at start. Mock scenarios live in `crates/hud-core/src/scenario.rs`.
- Every feature: mock scenario + unit tests + a section in `docs/test-checklist.md` (setup, steps, expected, pass/fail, VERIFY notes).
- Moose tests in game only at the very end. Don't ask him to test between milestones.

## Status

**Current milestone:** M4 Session and logs (next up).

### Done
- M1: overlay window, interact/hide hotkeys, tray, telemetry connection with passphrase auto-read, quantum panel, on-foot QT latch, arrival banner, settings window.
- Settings window restyle (frameless, HUD style). Moose likes it: use this style for every window.
- M2: per-context layouts (`app/src/overlay/layout.ts`, centre-third rule + sideways nudge), ship colours (`hud-core/theme.rs` + per-ship picks), alerts (`alerts.rs`, levels info/good/caution/danger) and alert-only mode, toasts (`events.rs`), streamer mode (`HudSnapshot::redact`) + hide from capture, single instance, autostart, show/hide with StarCitizen.exe and the exclusive-fullscreen hint (`app/src-tauri/src/watch.rs`). Frontend tests: `npm test` in `app/` (vitest).
- Visual check without the app: copy `app/dist` and add a stub `window.__TAURI_INTERNALS__` (see the scratch `stub.js` approach) and open it in the browser pane. Don't screenshot Moose's desktop.

- M3: vitals strip (off/low/always), range warnings (`hud-core/panels.rs` RangeTracker + `rates.rs`), helmet-off warning, contract card with deadline steps, location line, performance strip (debug info), arrival title (top middle, brief), memory warning (watch.rs working set). Frontend panels in `app/src/overlay/panels.ts`.

### Half-done
- Nothing.

### Next step
- M4: Game.log watcher (read-only tail). Find the log next to the game's channel folder (same lookup as passphrase.rs), then parse contract accepted/completed, payouts, deaths, jumps. Mark every log line format VERIFY in the checklist.

### Milestones left
- M4 Session and logs: Game.log watcher; session log; recap (with all-time playtime); refinery timer; notes and checklists.
- M5 Hauling mode (see plan).
- M6 Phone companion (see plan).

### Layout rule (Moose)
- Persistent panels on the left/right edges; the centre third stays clear. Top-middle allowed for brief items (arrival banner, cinematic title: leave the title at top middle). See plan.md.

### Open decisions for Moose
- Licence for our own code before going public.
- App name ("SC HUD Overlay" is a working name).
