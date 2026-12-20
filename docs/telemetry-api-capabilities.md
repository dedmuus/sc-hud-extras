# What the Star Citizen telemetry API can do

2026-12-20. Live, editable copy: https://claude.ai/artifact/Cm6QuV5s1s44zpLnhffUZB

Sources: the StarDeck plugin source, the official Star Citizen SDK 5.0.4 (in this folder), and the RSI developer docs. Everything below is read from the published protocol files, not guessed.

## The short version

- The game runs a small server on your PC (127.0.0.1, port 2942). Our overlay connects to it with a passphrase from the game's options.
- It pushes a snapshot of game state **20 times a second**. What's in it changes with what you're doing: on foot, EVA, piloting, crewing, turret. That is how StarDeck switches pages automatically, and our overlay can do the same.
- It can also **send about 190 non-combat game actions** (gear, lights, power, doors, flight assists, mining/salvage/scan modes, emotes), but only when you press something.
- Several apps can connect at once, so the overlay can run alongside StarDeck.

## How the connection works

- **Turn it on:** Options > Comms, FOIP, VR & Head Tracking > Game Telemetry = Yes. Optional: Game Telemetry Actions (lets apps press buttons), Game Telemetry Debug Info (FPS, ping, shard). Or use `user.cfg`:
  ```
  server.game.telemetry.enabled = 1
  server.game.telemetry.trigger.actions.enabled = 1
  server.game.telemetry.debug.displayinfo = 1
  ```
- **Passphrase:** shown on that options page; also saved in the game profile (`Profiles/default/attributes.xml`), which StarDeck reads automatically. Sent as `authorization: Bearer <passphrase>`.
- **Protocol:** gRPC + Protocol Buffers. Calls: `TelemetryStream` (live feed), `ListTriggerableActions`, `TriggerGameAction` (optional hold up to 10 s).
- **Other devices:** Local Services Access = External lets a phone/tablet/second PC connect. Not encrypted, so trusted home network only.
- **Testing without the game:** the SDK has a mock game server with sample frames.

## What the live feed contains

| Part | When | Contents |
|---|---|---|
| Game | Always | Menu / loading / in game, pause menu, game mode. With debug info: FPS, frame/GPU times, VRAM, ping, packet loss, server FPS, shard, universe clock. |
| You (actor) | Character exists | Health, oxygen, hunger, thirst, body temp, heart rate, gravity, pressure, intoxication. On foot / EVA / seated, seat name, crew role, operator mode (flight, guns, mining, salvage, scanning, quantum, refuel, turret, missile). aUEC, CrimeStat, handle. Location chain (system > planet > moon > place), jurisdiction, armistice zone. Outside temp, radiation, breathable air. |
| Tracked contract | While tracking one | Title, giver, current objective text, objectives done/total, expiry time. |
| Vehicle | At the controls | Name, maker, type, hull health, shields (overall + per face), lights, doors, gear/VTOL/transform, landed. Power per system. 10 warning lamps with minor/major/flashing. Master mode (NAV/SCM) + spooling. |
| Flight instruments | Piloting | Speed, altitude, radar altitude, vertical speed, heading, air density, G and peak G, hydrogen fuel, quantum fuel, boost, all flight-assist settings. |
| Quantum travel | Has a quantum drive | State, spool and calibration progress, destination, **ETA seconds**, **distance remaining**. |
| Weapons | Weapon controls | Group name, each weapon's power/ready state, flare and chaff counts, weapon HUD settings. |
| Turret | Manned turret | Night vision only. |
| Events | When they happen | Spawn, death, downed, respawn, enter seat, leave seat. |
| Force feedback | Not sent yet | Reserved for later. |

## What it does NOT give us

- No coordinates or position, so no live map dot.
- Nothing about other players or ships: no targets, radar contacts or scan results.
- No cargo, inventory, ammo counts, component temps or wear.
- No mining rock or salvage readouts, only that you're in that mode.
- No chat, party or org data.
- Combat actions can't be triggered.

## Rules that shape what we build (Star Citizen Developer Terms)

- **Display can be automatic, actions can't.** The overlay may change what it shows by itself, but must never press a game action unless you click/press something.
- Same action can't repeat within 200 ms.
- Free and non-commercial; donations allowed with conditions.
- Our own name and art; say it's unofficial and not endorsed by CIG; no CIG icons or logos.
- Telemetry stays on your devices.

## Tech options

- Official client is Rust, but any gRPC language works (C#, TypeScript via Electron/Tauri, Python).
- Best start: the SDK's Telemetry Viewer (Tauri 2: Rust back end, TypeScript UI) already connects and displays everything.
- Over the game: a transparent, always-on-top, click-through window works with borderless windowed, not exclusive fullscreen. A second monitor or phone/tablet avoids that.

## Feature ideas

**Automatic context switching**: layout follows what you're doing (on foot, EVA, pilot, crew, turret, mining/salvage/scan, menus); hides in pause menu and loading.

**On foot / EVA**: compact vitals with warnings only when needed; unbreathable air, radiation, temperature alerts; where am I + jurisdiction + armistice + CrimeStat.

**Piloting**: quantum panel (destination, ETA countdown, distance, arrival clock time); fuel and boost with low warnings and a burn-rate estimate; warning lamps panel that appears only when something flashes; landing helper (radar alt, vertical speed, gear) when low and slow; shields per face and hull.

**Missions**: tracked contract card with objective, progress and deadline countdown.

**Session stats (kept locally)**: aUEC earned/spent this session, deaths, time per activity, jumps made; performance strip (FPS, ping, server FPS, shard).

**Buttons (optional)**: one-click gear, lights, doors, power, assists, modes, in the overlay or on a phone/tablet.

## Open questions

1. Where should the overlay live: over the game, second monitor, phone/tablet, or more than one?
2. Display only, or clickable buttons too?
3. Which idea groups first? Suggested start: automatic context switching plus two or three panels.
