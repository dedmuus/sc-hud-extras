<p align="center"><img src="docs/images/banner.png" alt="SC HUD Extras" width="100%"></p>

# SC HUD Extras

A heads-up overlay for Star Citizen. It sits on top of the game in its own window and shows what the game reports through its **official telemetry API**: quantum travel timers, ship alerts, your vitals, contracts, a hauling route planner, and a recap when you log off.

> Unofficial fan project. Not endorsed by or affiliated with Cloud Imperium Games or Roberts Space Industries. Star Citizen® is a trademark of Cloud Imperium Rights LLC.

<p align="center"><img src="docs/images/hud-pilot.png" alt="The overlay while flying: quantum timer, hauling route, alerts, notes and timers" width="100%"></p>

## Features

| | |
|---|---|
| **Quantum travel** | Destination, ETA and distance. The timer stays up when you leave the seat mid-jump, and an arrival banner tells you when you're there. |
| **Alerts** | Incoming missiles, low fuel (with time left at the current burn), shield and hull damage, low oxygen with your helmet off, memory running low. |
| **Hauling panel** | Every accepted cargo contract merged into one route: lettered, coloured stops, what to load and drop at each, run profit and aUEC per hour, and a cargo hold plan for your ship. Keep it on, or let it show only while you have cargo contracts. |
| **How you died** | After a death, a pop-up says what happened when the game records it: your ship destroyed, a named killer, or suffocation. |
| **Vitals and place** | Health, oxygen, hunger, thirst and body temperature; where you are, jurisdiction and armistice zones. |
| **Notes and timers** | A checklist you tick off with a hotkey, and refinery timers that alert when done. |
| **Session recap** | When you close the game: earnings by source, contracts, quantum jumps, deaths, time per activity, and your all-time playtime. |
| **Layouts** | Panels you drag where you want them, saved separately for flying, on foot and crew seats. Colours follow your ship's manufacturer. |
| **Modes** | Minimal (one-line panels), alert-only, streamer mode (hides places, money and player names), hide everything. |
| **Phone companion** | Optional. Pair a phone on your Wi-Fi with a QR code and PIN, see the HUD on it, and tap the game's own telemetry actions. |
| **Trade ideas** | Optional, off by default. Commodity prices from [UEX](https://uexcorp.space) for the terminal you're at. |

<table>
<tr>
<td width="50%"><img src="docs/images/hud-foot.png" alt="On foot: hauling route, quantum timer and notes"><br><sub>On foot: the hauling route and quantum timer move to the right.</sub></td>
<td width="50%"><img src="docs/images/death.png" alt="Death pop-up"><br><sub>The "how you died" pop-up and refinery timers.</sub></td>
</tr>
<tr>
<td><img src="docs/images/recap.png" alt="Session recap window"><br><sub>Session recap when the game closes.</sub></td>
<td><img src="docs/images/settings.png" alt="The hub window"><br><sub>The hub: status, quick switches, every setting and the last session in one window.</sub></td>
</tr>
</table>

## Safe with Easy Anti-Cheat

The overlay only uses what CIG provides for tools like this, and files the game writes for you to read:

- The **official telemetry API** (gRPC on `127.0.0.1`, turned on in the game's options).
- **Files on disk, read-only**: `Game.log`, your `attributes.xml` profile, and your own `Data.p4k` (for the star map and ship cargo grids, read on your PC and never shipped).
- **Windows process stats** (memory use of the game process).

It does **not** inject DLLs, hook DirectX or graphics, read or write game memory, simulate input into the game, or change game files. The overlay is its own separate, always-on-top window.

One thing to know: Star Citizen blocks normal global hotkeys while it has focus, so the app can install a **low-level keyboard hook that watches only the overlay's own hotkeys** (like Discord push-to-talk). Those combos are kept from the game so they don't trigger binds; every other key passes through untouched. It is on by default and can be switched off in Settings › Hotkeys.

The overlay itself never sends game actions. The optional phone companion sends one official telemetry action per tap, only while you have it turned on.

## Install

1. Download the **`…_x64-setup.exe`** from [Releases](https://github.com/dedmuus/sc-hud-extras/releases) and run it. It installs for your Windows user only (no admin needed) and adds a Start menu shortcut.
   The installer isn't code-signed yet, so Windows SmartScreen may warn: click **More info › Run anyway**.
2. In Star Citizen: **Options › Comms, FOIP, VR & Head Tracking › Game Telemetry = Yes**, and play in **borderless windowed** mode (exclusive fullscreen hides overlays).
3. Start **SC HUD Extras**. It sits in the tray, finds your Star Citizen folder and telemetry passphrase by itself, and shows up when the game runs. Opening it from the Start menu (or clicking the tray icon) shows the **hub**: one window with the status, quick switches, every setting, the last session's recap and updates. Press **Numpad 0** to move panels.

**Phone page stuck loading?** Turn off any VPN on the phone and the PC, put the phone on the same home Wi-Fi (not mobile data or a guest network), and allow the app when Windows Firewall asks.

**Updates:** from v0.1.1 on, the app can look for new versions. The hub's Updates page asks first (it contacts github.com), shows your version and a **Check now** button, and the tray menu says "Update to x.y.z…" when there is one. Updates are signed and only install when you click **Install and restart**. If you have v0.1.0, install v0.1.1 by hand once; after that the app updates itself.

Uninstall from Windows Settings › Apps.

## Build from source

On Windows:

1. Install [Rust](https://rustup.rs) (MSVC toolchain), [Node.js](https://nodejs.org) 20 or later, and `protoc`:
   ```powershell
   winget install --id Google.Protobuf -e
   ```
2. Clone the repository and start it:
   ```powershell
   cd app
   npm install
   npm run app
   ```
   Or double-click **`Start SC HUD.cmd`**. The first build takes a few minutes.
3. To build the installer: `npx tauri build` in `app/` (output in `target/release/bundle/nsis`).

Releases are built on GitHub: Actions › **Release** › Run workflow, with a tag such as `v0.1.1`. It tests, builds the installer and the signed update file (`latest.json`), and attaches them to a draft release to check and publish. Publish it as a normal release, not a pre-release, or the app's updater won't see it. Raise the version in `app/src-tauri/tauri.conf.json`, `app/src-tauri/Cargo.toml` and `app/package.json` first. Repository secrets: `TAURI_SIGNING_PRIVATE_KEY` and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` (required, signs updates), `UEX_TOKEN` (optional).

To try it without the game: `npm run app:mock` (or **`Start SC HUD (mock).cmd`**) plays a short fake session with a quantum jump and two hauling contracts. Mock sessions are never saved or counted in your playtime.

## Hotkeys

All on the numpad, changeable in Settings.

| Key | Action |
|---|---|
| Numpad 0 | Interact mode: drag panels, switch layouts, turn panels on or off. Press again to return to the game. |
| Numpad 1 | Hide or show everything |
| Numpad 2 | Minimal mode |
| Numpad 3 | Alert-only mode |
| Numpad 4 | Hauling panel |
| Numpad 5 | Notes |
| Numpad 6 | Tick the next note |
| Numpad 7 | Streamer mode |

Unbind these keys in the game so they don't do two things at once.

## Phone companion

Off by default. When you turn it on in Settings, the app opens a small web server on your local network (port shown in Settings) and shows a QR code. Scanning it pairs the phone; a PIN is only needed if you type the address by hand. Only paired phones get data; five wrong PINs lock PIN pairing for a minute; turning it off closes the server. Windows may ask whether to allow it through the firewall: allow it on private networks only.

The phone page is a touch deck for people without a Stream Deck, plus the info the game's HUD doesn't always show:

- **Deck:** big buttons on pages (Flight, Weapons, On foot, Mining & salvage, Turret, Custom). With **Auto** on, the page follows what you're doing in game (pilot seat, on foot, turret, mining or salvage mode); tap a page to stay on it. Buttons light up when the game reports that state (gear, lights, doors, locks, power, shields, flight assists, weapon HUD settings). "Hold" buttons send a hold for as long as you press, up to 10 seconds.
- **Edit:** add any action the game offers, remove or move buttons, pick icons, add, rename or delete pages. The deck is saved on the PC, so every paired phone gets the same one.
- **Info:** alerts, quantum ETA and distance, contract objective and time left, hauling stops and profit, location with jurisdiction, armistice and CrimeStat, fuel and quantum fuel with range, on-foot vitals, and this session's time, aUEC, contracts and jumps.
- Upright, Deck and Info are two tabs; sideways (or on a tablet) they sit side by side. Add the page to your home screen, or tap the full-screen button, to hide the browser bars.

Every button press is one official telemetry action sent only when you tap it. The game decides which actions apps may press (about 190 non-combat ones); there is no keyboard simulation, so anything the game doesn't offer can't be added.

## Building and testing

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets
cd app; npx tsc --noEmit; npx vitest run
```

| Path | What it is |
|---|---|
| `app/` | The overlay app: Tauri 2 (Rust in `app/src-tauri`, TypeScript UI in `app/src`). |
| `crates/hud-core/` | Overlay logic without UI: quantum timer, alerts, hauling, game log reader, session recap. |
| `crates/gamedata/` | Reads the player's own `Data.p4k` (star map, cargo grids) with StarBreaker. |
| `crates/sc-*` | CIG's telemetry SDK crates, under CIG's licence (`crates/LICENSE-CIG`). |
| `starcitizen-sdk-sc-5.0.4/` | The Star Citizen SDK sources and docs it came from (binaries and CIG art left out). |
| `docs/` | The plan, API notes and the in-game test checklist. |

UEX prices need an API token: put it in `app/src-tauri/uex-token.txt` (ignored by git) or the `UEX_TOKEN` environment variable. Without one, the trade panel stays off.

## Credits and licences

- Our own code: [MIT](LICENSE).
- Star Citizen telemetry SDK © Cloud Imperium Games, under the [Star Citizen Developer Terms and Licence](crates/LICENSE-CIG) (free, non-commercial projects). Notices in `crates/NOTICE-CIG`.
- [StarBreaker](https://github.com/diogotr7/StarBreaker) (MIT) for reading `Data.p4k`. See [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
- [UEX](https://uexcorp.space) for commodity prices.
- Fonts: Electrolize and Saira Condensed (SIL Open Font License), via Fontsource.
- All artwork here is our own. No CIG art is included.

Reference: [RSI telemetry docs](https://developers.robertsspaceindustries.com/sc/sdk/5.0.0/telemetry/) · [SDK source](https://github.com/cig-oss/starcitizen-sdk) · [StarDeck plugin](https://github.com/cig-oss/sc-stardeck-plugin)
