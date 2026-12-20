# Overlay plan

Last updated 2026-12-20. Decisions are Moose's; "Proposed" items are ideas still up for discussion.

## Anti-cheat safety (hard rule, Moose, 2026-12-20)

Star Citizen uses Easy Anti-Cheat, so the overlay stays on the safe side:
- **Allowed:** the official telemetry API, files on disk read-only (`Game.log`, `attributes.xml`, read-only `Data.p4k` extraction), and OS-level process stats such as working-set size via `sysinfo`.
- **The overlay is its own separate topmost window.**
- **Never:** DLL injection, DirectX or other graphics hooks, reading or writing the game process's memory, simulating input into the game, or changing game files.
- If a feature would need any of these, stop and flag it instead of building it.
- **Exception approved by Moose (2026-12-20):** a Windows low-level keyboard hook (`WH_KEYBOARD_LL`), because Star Citizen blocks normal app hotkeys while it has focus. It only compares key presses with our own hotkey combos and passes every key on unchanged. It never blocks, sends or injects keys and never touches the game process. It's a setting ("Hotkeys work inside the game", on by default) and falls back to normal hotkeys when it's off.

## Updates from Moose, 2026-12-20 (before building)

- **Wallet never shows all the time.** The game doesn't tell us when mobiGlas is open (telemetry only reports the pause menu), so the balance appears only in the **end-of-session recap**. A short "+2,400 aUEC" pop-up when a payment lands is still allowed.
- **Arrival banner:** when you reach your destination, a banner at the **top of the screen** says "Arrived at <place>" (below the compass; it can be moved).
- **Quantum timer keeps running after you leave the seat** (Moose, 2026-12-20). Telemetry only sends ship data while you're at the controls, so the app remembers the arrival time (game clock + ETA) at the moment you stand up. A small timer, "QT → <destination> 2:41", stays on screen while you walk around the ship. A "1 minute to arrival" heads-up gives you time to get back to the seat. At zero the "Arrived at <place>" banner shows wherever you are. It's confirmed when your location in telemetry (still sent on foot) changes to the destination. If you sit back down, the live ETA takes over again.
- Limits: while you're out of the seat we can't see interruptions (for example the jump being cut short), so the timer is the planned arrival. If the location doesn't change to the destination within about 30 s of zero, the banner says "Should have arrived. Check your position" instead.
- **Range warnings:** oxygen time left, quantum fuel range and fuel range show **only when they drop to 40% or less** (the threshold is a setting). They're hidden otherwise.
- **Every hotkey can be changed in Settings**, with conflict warnings and a reset to defaults. The defaults are chosen to avoid common Star Citizen bindings.
- **Built for the public:** it will go on GitHub eventually, so there's a first-run setup, clear settings, and no personal paths or data in the code. **For now it's local only, with no GitHub repo yet.**

## Screen layout rule (Moose, 2026-12-20)

- Persistent information panels (quantum, on-foot timer, alerts, later vitals, contract, location, performance, hauling) sit on the left and right edges. The centre third of the screen, horizontally and vertically, stays clear in every context layout.
- Dragging a persistent panel into the centre shows a warning outline in interact mode, and on release it is nudged sideways out of the centre.
- Brief items are allowed at the top middle: the arrival banner and the cinematic arrival title stay where they are. Toasts sit on the right side.
- Each context (on foot, pilot, crew, turret, mining/salvage/scan) has its own saved positions, as screen percentages.

## Decisions

- **Main target: an overlay on top of the game.** Transparent, always on top, and **never clickable** (mouse clicks pass through to the game). Display only.
- **Companion for phone or tablet: optional, off by default.** This is the only place with clickable buttons that send game actions.
- **Features: build them all**, then trim later.
- **Look: a sci-fi HUD.** Thin outlines, corner brackets, ring gauges, tick tapes, glow, monospace numbers. Inspiration: the two cyan HUD concept images Moose sent.
- **Layout: draggable panels.** They can be moved away from Star Citizen's own HUD, and positions are saved in profiles.
- **Settings:** start automatically with Star Citizen, plus opacity control.

## Where the game's own HUD sits

From Moose's pilot screenshot and his gameplay video (walking a ship interior, then a crew/turret seat in space).

**On foot (video):** the HUD is almost empty. It has a compass tape at the top centre, heart rate (BPM) at the bottom left, the party/network badge at the top right, pitch tick marks at the middle of each edge, and floating name tags. **Health, oxygen, temperature, hunger and thirst are not on screen.**
- Free space: almost everything. Best spots are the upper left (below the compass line), the bottom right, and the lower centre.

**Pilot seat (screenshot):** the ship hologram and weapon group are top left. Chat is in the middle of the left side. Power management is bottom left. Speed, G and the warning lamps are bottom centre. VTOL, gear, G-safe, decoys and scanning are bottom right. The name tag is top right.
- Free space: the upper right below the tag, and both sides at middle height.

**Crew / turret seat (video):** gimbal and group are top left. The target hologram, with faction and velocity, and the shield numbers are top right. The scanning, radar and power screens are part of the cockpit across the bottom third. The aim reticle and "GUNS (ALL)" are centre.
- Free space: the left side at middle height, and the right side between the target hologram and the screens.

**Top centre is where the game shows its own pop-ups** (for example "Party: X disconnected"), so our pop-ups go elsewhere: the right side at middle height by default.
**The cockpit screens are physical displays in the cockpit,** so we never cover them, because they move with your head.

## Proposed: how it works

- **App:** Tauri 2 (Rust back end and web UI), the same stack as CIG's Telemetry Viewer. It is light, the HUD can be styled with CSS and SVG, and the same UI can be served to a phone.
- **Interact mode:** see "Interacting with the overlay" below.
- **Layout per situation:** separate saved positions for on foot, piloting, crew/turret and mining/salvage/scan, because the game's HUD moves between them. Optionally a layout per ship (from the ship's class name), since each cockpit puts its HUD in a different place.
- **Positions stored as screen percentages,** so a layout survives a change of resolution or monitor.
- **Auto start:** a small tray app starts with Windows (optional). It watches for StarCitizen.exe, shows the overlay when the game runs, and hides it when the game closes.
- **Auto connect:** read the telemetry passphrase from the game profile, as StarDeck does, with manual paste as a fallback.
- **Needs borderless windowed mode** in Star Citizen. Exclusive fullscreen hides overlays. The app should detect this and tell you.
- **Phone companion:** the PC app serves a web page on your home network, and you scan a QR code to open it. The game itself stays set to Local Only, and our app relays the data. A pairing PIN protects it. Off by default.
  - Built (M6): Settings › Phone companion (toggle, port, QR, PIN, new PIN, unpair all). The phone page shows alerts, quantum, fuel and vitals rings, contract and hauling stops, and buttons for the game's own allowlist of actions (`ListTriggerableActions`). Each tap sends one `TriggerGameAction`; at most one every 300 ms and 30 a minute; holds up to 10 s. Paired phones get a random token; five wrong PINs lock pairing for a minute. Nothing is sent on a timer or in sequences.

## Feature list: only what the game doesn't already show

Rule (Moose, 2026-12-20): **no redundancy.** If Star Citizen already shows a value on screen, the overlay doesn't repeat it. The overlay shows what the game hides, buries in mobiGlas, or never works out for you.

**Dropped from the overlay** (the game already shows them): heart rate, compass, speed, altitude, G, fuel %, shields, hull, warning lamps, gear/VTOL/G-safe, decoys, weapon group, target info, master mode.

**Brought back after watching the video:** on-foot vitals. The game doesn't show health, oxygen, temperature, hunger or thirst on foot, so the overlay *can* show a compact vitals strip. It is a setting with three choices: **Off**, **Only when something is low** (the default), and **Always**. Moose doesn't want it showing all the time.

**Kept: hidden or buried data**
- Quantum: ETA countdown and local arrival time, distance left, destination.
- Contract: deadline countdown that changes colour at 10, 5 and 1 minutes, plus objective progress (the timer is otherwise only in mobiGlas).
- Wallet: shown only in the end-of-session recap and in short pop-ups when a payment lands (see the updates above).
- Location line: system > planet > place, jurisdiction, armistice badge, CrimeStat (always visible instead of only when it changes).
- Performance: FPS, ping, server FPS, shard (otherwise only with the debug console).

**Kept: values we calculate (the game never shows these)**
- Fuel range: time and distance left at the current burn rate.
- Oxygen and quantum fuel time left at the current rate.
- Session stats and recap: earnings, deaths, jumps, time per activity.
- Event pop-ups: +/- aUEC, CrimeStat changed, entered or left armistice or a jurisdiction, downed or died, quantum arrival.

**Context switching** still decides which of these panels show, for example quantum only while seated, wallet and location on foot. It fades in the pause menu and on loading screens.

**Phone companion (optional, off by default):** it isn't on top of the game, so it can show the full instruments (vitals, shields, fuel, lamps) as well as the action buttons.

## Hauling mode (confirmed by Moose, 2026-12-20)

**A mode you switch on and off.** It's off by default. Turn it on with a hotkey (for example Ctrl+Shift+H), from the tray menu, or from the phone. There's an optional setting to switch it on automatically when you accept a hauling contract, and off when the last one is done. That only changes what's displayed, so the rules allow it. While it's off, no hauling panels show.

Everything below is in, except contract capture, which Moose left out. See `references.md` for where each idea comes from.

**From telemetry:**
- **Run card:** current objective, progress, deadline countdown, reward.
- **Auto-ticking stop checklist:** a stop is ticked when your location matches it, then a pop-up shows the next stop.
- **Wrong-destination hint:** appears when the quantum target isn't the next stop.
- **Run profit and aUEC per hour.**
- **Arrival banner (one setting, Moose 2026-12-20):** Settings > Panels has "Arrival banner" on/off (default on) and a style: **Simple** (a plain "Arrived at <place>" banner) or **Cinematic** (a large place name with planet · system; default). Only one banner shows per arrival; the chosen style replaces the other. It covers quantum arrival (including the on-foot arrival and its "Location confirmed" / "Check your position" follow-ups) and reaching a new place; the new-place title is skipped for a minute after a quantum arrival at the same place. Minimal mode shrinks the Simple style; Cinematic stays as it is.

**From other sources:**
- **All accepted contracts** read from `Game.log` (as NexusApp and BCA do), merged into pickup and drop-off stops for each location.
- **Best route order** for stacked contracts (BCA, Pyro-Router).
- **Hold plan:** which crate goes in which grid, coloured by destination (CargoPlan's ship cargo data, MIT).
- **Commodity prices and trade routes (UEX):** off by default. Turning it on asks for permission to use the internet first, and it stays off if you say no.

**Left out:** contract capture (OCR on the contract screen). Its only real benefit is comparing offers at a terminal before you accept them. `Game.log` already picks up the contracts you do accept. It can be added later if wanted.

## Notes and checklists (separate feature, confirmed 2026-12-20)

This works everywhere, not just in hauling mode, and has its own on/off setting.
- A notes pad, and reusable checklists (pre-flight, "check the hold before leaving", and your own).
- Hauling mode's stop list can appear in it, but the feature works without hauling mode.

## Interacting with the overlay (confirmed 2026-12-20)

The overlay is click-through by default, so the mouse goes to the game.
- **Interact hotkey** (for example Ctrl+Shift+O): press it once and the mouse cursor is freed onto the overlay. You can then tick checklist items, type notes, drag and resize panels, and toggle modes. Press it again and the mouse goes back to the game, and the overlay is click-through again.
- A "tick next item" hotkey ticks off checklist items without freeing the mouse.
- The overlay never sends game actions, even in interact mode. Game action buttons live only on the phone companion.

## Added from the second GitHub scan (Moose, 2026-12-20)

Sources and licences are in `github-scan-2026-12-20.md`. Only these items were chosen; the rest of that scan is left out.

**Alerts**
- **Ship rental countdown and refinery job timer.** Read from `Game.log` (idea and MIT code: theseuscz-cmyk/sc-telemetry). They follow the same rule as other alerts: hidden until close to the end, then shown.
- **Memory-leak warning:** a pop-up when Star Citizen's RAM use keeps climbing over time. We read the game process's memory with `sysinfo`, which is already in the stack (idea: Na0f3l/Sc-companion, MIT).
- **Helmet-off warning:** telemetry has no helmet on/off field. It does say whether the air is breathable and reports your oxygen level. So the warning fires when the air isn't breathable and your oxygen is falling, which in practice means your helmet is off or broken (idea: VerseKit, idea only).
- **Panel frames change colour as things get worse:** the normal theme colour, then orange, then red (idea: citizen-telemetry, idea only). This applies to every alert panel (ranges at 40%, rental, refinery, contract deadline and so on).

**Recap**
- **Total playtime across all sessions** (Moose, 2026-12-20): every session's length is added up in the local session log, and the recap shows the all-time total. No weekly breakdown. This is for a later milestone, not milestone 1.
- **Earnings split by type:** trading, contracts, upkeep (fuel, repairs, fines, rentals) and refinery. Wallet changes come from telemetry, and `Game.log` says what each change was for (theseuscz-cmyk/sc-telemetry, MIT).

**Piloting (not only hauling mode)**
- **Nearest refuel or repair:** when you're piloting, a small line such as "Nearest refuel: Port Tressler, 1.2 Gm". It shows on its own when fuel or hull is low, and on request with a hotkey.
- **Data:** star map coordinates for about 1,800 places, extracted from the player's own Star Citizen install with StarBreaker (MIT, Rust) on first run and after each patch. We don't use scunpacked-data, because it has no licence.
- **Limit:** telemetry gives no live position, only the name of the place you're at or nearest to. So "nearest" is measured from that named place. It's accurate at stations and planets, and rough in deep space between them.

## Minimal mode (Moose, 2026-12-20)

An option in Settings > Display, off by default, with a rebindable hotkey and a tray toggle. Every panel shrinks to its most useful value(s), one compact line where possible, with smaller fonts and padding and no decorative frames or corner brackets; only the alert colour edge stays.
- Quantum: "→ Baijini · 2:41". Contract: "4:12 · 2/5". Hauling: next stop only, "B: Drop 8 SCU · Area18".
- Ranges: "FUEL 12m". Location: place plus armistice/CrimeStat marks only. Performance: "fps · ping".
- Toasts and the Simple arrival banner get shorter and smaller; the Cinematic style stays as it is.
- Alerts still turn orange/red. Panel positions are shared with normal mode.

## Own design, not clones (Moose, 2026-12-20)

Other projects give data and ideas only. Our code, our UI in our HUD style, fitted into our flow (context switching, centre kept clear, alert colours, hotkeys, streamer mode). Ship cargo grids and star map positions come from the player's own game files (read-only), not from other projects' data releases: sc-cargoplan's ship data is CIG material licensed to that project only, and its positions come from scunpacked-data, which has no licence.

### Review: features that started from other projects' ideas (2026-12-20)
No code or art was copied from any of them. Each one is written from scratch and fits our own flow:
- **Hold plan** (idea: sc-cargoplan, BCA). Ours is a small top-down grid inside our hauling panel, not a separate window. Grid sizes are read from the player's own game files. One contract per stack, and the last delivery goes deepest. No reading contracts off the screen.
- **Hauling stops** (idea: NexusApp, BCA). Ours is one HUD panel with a letter and colour per contract, plus our own extras: next-stop pop-up, wrong-destination alert, profit per hour, turning itself on and off, nearest-first route from map distances, and a one-line minimal version.
- **Cinematic title** (idea: star-big-title). Ours is drawn in our HUD style and joined with the quantum arrival into one "Arrival banner" setting (Simple or Cinematic). It also carries our "Location confirmed" and "Check your position" states. Moose likes it as it is: keep it.
- **Notes and refinery timers** (idea: citizen-assistant, NexusApp). Ours are checklists you can tick with a hotkey, plus manual timers in HUD panels.
- **Phone second screen** (idea: BCA). Ours shows HUD rings and live cards, and it is the only place with game action buttons.
- **Trade prices** (idea: ArkanisOverlay, UEX). Ours shows only the 3 best trades at the terminal you're standing at, and it is off until you allow internet use.
- **Hide from capture** is just a Windows window flag; there's no design to copy.

## Colour follows the ship (confirmed 2026-12-20)

The HUD colour changes automatically to match the ship you sit in. Telemetry gives the ship's manufacturer and exact model (`vehicle.state.manufacturer`, `class_name`), so this works with no extra data source.
- **Colour per manufacturer:** we ship a starting table (for example one colour for Drake, one for Aegis, one for RSI). The exact colours still need checking in game.
- **You set the colours, mainly by manufacturer:** in interact mode, the colour picker has two buttons: "Set for all [manufacturer] ships" (the main one) and "Set for this ship only". There's also a list in Settings where every manufacturer's colour can be edited.
- **Which colour wins:** this ship's own colour, then the manufacturer's colour, then the default.
- **On foot:** your own default colour (cyan, matching the on-foot visor in the video), or a colour you pick.
- **A setting to turn auto colour off** and always use one colour.
- **The colour fades** over about half a second when you sit down or stand up. Warning colours (red alerts, contract under 1 minute) stay the same in every theme, so they always read as warnings.

## Extras

Confirmed by Moose (2026-12-20): alert-only mode, event pop-ups, streamer mode, hide-all hotkey, end-of-session recap. The rest are still proposed.


- **Alert-only mode:** panels stay hidden until something matters (contract under 5 minutes, quantum arrival soon, fuel range running out), then show and fade out.
- **Event toasts:** died or downed, entered or left armistice, CrimeStat changed, entered a jurisdiction, +/- aUEC, quantum arrival.
- **Optional sound cues** (off by default): low oxygen, contract expiring, quantum arrival.
- **Streamer mode:** hides the aUEC balance, handle, location and shard with one toggle.
- **Hide-all hotkey:** clears the screen instantly.
- **Hide from recordings:** streamer mode can keep the overlay out of OBS and screenshots (`WDA_EXCLUDEFROMCAPTURE`, from citizen-assistant).
- **Themes:** cyan (inspiration), SC amber (matches the game), or a custom colour, plus opacity per panel and overall, glow strength and scale.
- **Session log saved locally,** so you can look back at past play sessions. It never leaves the PC.
