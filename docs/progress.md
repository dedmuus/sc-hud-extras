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

**Current milestone:** M2 Core behaviour (next up).

### Done
- M1: overlay window, interact/hide hotkeys, tray, telemetry connection with passphrase auto-read, quantum panel, on-foot QT latch, arrival banner, settings window.
- Settings window restyle (frameless, HUD style). Moose likes it: use this style for every window.

### Half-done
- Nothing.

### Next step
- M2: context-based layouts (per-context saved positions).

### Milestones left
- M2 Core behaviour: context layouts; colour follows ship; alert framework + alert-only mode; event toasts; streamer mode (+ hide from capture); single instance; autostart + show/hide with StarCitizen.exe; exclusive-fullscreen hint.
- M3 Panels: vitals strip; range warnings; helmet-off warning; contract card; location line; performance strip; cinematic arrival title; memory-leak warning.
- M4 Session and logs: Game.log watcher; session log; recap (with all-time playtime); refinery timer; notes and checklists.
- M5 Hauling mode (see plan).
- M6 Phone companion (see plan).

### Open decisions for Moose
- Licence for our own code before going public.
- App name ("SC HUD Overlay" is a working name).
