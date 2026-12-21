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

**Current milestone:** all milestones (M1–M6) built. Next: Moose tests everything in game with `docs/test-checklist.md`, then fixes.

### Done
- M6 phone companion (`app/src-tauri/src/companion.rs`, axum on 0.0.0.0:<port> only while on; `phone.html`/`phone.ts`): QR + PIN pairing (tokens and PIN in the store key "companion", not in Settings), live HUD, buttons from the game's ListTriggerableActions, one TriggerGameAction per tap, 300 ms gap and 30/min limit, holds ≤ 10 s, five wrong PINs lock for a minute. Not run against the real app or game yet (needs a Windows firewall answer from Moose). Checklist section 15.
- Minimal mode: setting (Display), hotkey Ctrl+Shift+F4, tray item; one-line panels (`overlay/minimal.ts`), short alert texts (`Alert.short` in hud-core), interact mode shows full panels. Checklist section 14.
- Arrival banner: one setting with Simple or Cinematic style (`overlay/arrival.ts`); one banner per arrival. Checklist 9.3.
- M5 rest: UEX prices (opt-in, `prices.rs`, trade panel on foot), star map and ship cargo grids read from the player's Data.p4k with StarBreaker crates (`crates/gamedata`, cached in app data `starmap.json`), nearest refuel/repair in the fuel alert, distance route order, hold plan grid in the hauling panel (`holdplan.rs`, `overlay/hold.ts`), panels push down instead of overlapping. Checklist sections 12–13.
- M5 core: `hud-core/hauling.rs` (contracts → stops from Game.log delivery objectives + CreateHaulingObjectiveHandler pick-ups linked by cargo id; auto-tick by location / objective progress; route order without distances; letters and colours; next-stop toast; wrong-destination alert; run profit and aUEC/h; streamer redaction), overlay hauling panel (`overlay/hauling.ts`, left when seated, right on foot, max 4 open stops), settings haulingMode / haulingAuto, hotkey Ctrl+Shift+F5, tray item. Checklist section 11.
- M4: Game.log reader (`hud-core/gamelog.rs`, app `logwatch.rs`, mock replays `scenario::log_lines()`), session tracker (`session.rs`, in HudCore), session JSON saved in app data `sessions/` when the game closes, recap window (`recap.html`, tray "Session recap…"), all-time playtime from logs (`playtime.rs`), notes/checklists panel (hotkeys Ctrl+Shift+F7 toggle, Ctrl+Shift+F6 tick next, edit in interact mode, store notes.json), manual refinery timers (same store). Checklist section 10.
- M1: overlay window, interact/hide hotkeys, tray, telemetry connection with passphrase auto-read, quantum panel, on-foot QT latch, arrival banner, settings window.
- Settings window restyle (frameless, HUD style). Moose likes it: use this style for every window.
- M2: per-context layouts (`app/src/overlay/layout.ts`, centre-third rule + sideways nudge), ship colours (`hud-core/theme.rs` + per-ship picks), alerts (`alerts.rs`, levels info/good/caution/danger) and alert-only mode, toasts (`events.rs`), streamer mode (`HudSnapshot::redact`) + hide from capture, single instance, autostart, show/hide with StarCitizen.exe and the exclusive-fullscreen hint (`app/src-tauri/src/watch.rs`). Frontend tests: `npm test` in `app/` (vitest).
- Visual check without the app: copy `app/dist` and add a stub `window.__TAURI_INTERNALS__` (see the scratch `stub.js` approach) and open it in the browser pane. Don't screenshot Moose's desktop.

- M3: vitals strip (off/low/always), range warnings (`hud-core/panels.rs` RangeTracker + `rates.rs`), helmet-off warning, contract card with deadline steps, location line, performance strip (debug info), arrival title (top middle, brief), memory warning (watch.rs working set). Frontend panels in `app/src/overlay/panels.ts`.

### Half-done
- Nothing half-done. M4 finished (see Done).
- Findings from Moose's logs (read-only): Game.log is in the channel folder (LIVE\Game.log); old logs in LIVE\logbackups (2000+ files since Mar 2025). No refinery lines in any log, so the refinery timer is manual. No death line found; deaths come from telemetry ActorDead.

### Releases (decided 2026-12-21)
- Public repo: github.com/dedmuus/sc-hud-extras (MIT). Commit as dedmuus (repo-local git config); push with the dedmuus gh account.
- v0.1.0 (beta) was built on Moose's PC. From the next update on, build releases with the GitHub Actions workflow `.github/workflows/release.yml` (Actions › Release › Run workflow, tag e.g. v0.1.1): no personal paths in the binary. Bump the version in `app/src-tauri/tauri.conf.json`, `app/src-tauri/Cargo.toml` and `app/package.json` first. UEX prices need the repo secret UEX_TOKEN (set 2026-12-21).
- App updates (v0.1.1): Tauri updater plugin (`app/src-tauri/src/updates.rs`), endpoint releases/latest/download/latest.json, signed with the key in Moose's %USERPROFILE%\.tauri\sc-hud-extras.key (password in sc-hud-extras.key.password next to it; never in the repo). Public key in tauri.conf.json. Repo secrets TAURI_SIGNING_PRIVATE_KEY and TAURI_SIGNING_PRIVATE_KEY_PASSWORD. Releases must not be pre-releases (releases/latest skips them). Setting updateCheck ask/on/off; install only on the player's click.

### Next step
Tested 2026-12-20/21 (live game, then the mock game for the rest): quantum timer and latch, arrival banner, fuel warning, vitals strip, layout profiles, hauling (mock), notes, refinery timer, alert-only, minimal, streamer, hide all, phone pairing and live HUD. Still to test in game:
- helmet-off warning (9.8)
- armistice/jurisdiction pop-ups (6.2), respawn toast (6.3)
- contract card
- hauling with real contracts (pick-ups ticking, 11.2–11.3)
- how-you-died pop-up (16.11)
- session recap opening when the game closes

The mock game (`npm run app:mock`) is never saved as a session or counted in playtime.

### Decided (2026-12-20)
- StarBreaker: yes, used as git crates (MIT, notice in THIRD_PARTY_NOTICES.md). Source in `tools/` (git-ignored).
- CargoPlan ship data: not copied (its data is CIG material licensed to that project; positions from unlicensed scunpacked-data). Ship grids come from the player's own Data.p4k instead.
- UEX: built, off by default, optional token.

### Layout rule (Moose)
- Persistent panels on the left/right edges; the centre third stays clear. Top-middle allowed for brief items (arrival banner, cinematic title: leave the title at top middle). See plan.md.

### Open decisions for Moose

- App name: SC HUD Extras (decided 2026-12-21). Licence: MIT. Public repo: github.com/dedmuus/sc-hud-extras.
