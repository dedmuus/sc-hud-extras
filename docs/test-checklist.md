# In-game test checklist

Run this in one go once every milestone is built. Work top to bottom: the riskiest assumptions come first,
then each feature with its quickest checks first. Tick a box and write notes under any item that fails.

Items marked **VERIFY** rest on something we couldn't confirm without the game. The note says what to look at.

## Riskiest assumptions (test these first)

1. **VERIFY: the overlay shows over the game in your display mode.** Fullscreen may hide it; Borderless always works. See 1.1.
2. **VERIFY: the quantum destination name matches the location name you get after arriving.** The on-foot arrival is confirmed by comparing them. See 2.4.
3. **VERIFY: the vehicle data disappears when you leave the seat, and the ETA is in seconds of game time.** The on-foot timer depends on it. See 2.3.
4. **VERIFY: the passphrase is read from your game profile.** See 1.2.
5. **VERIFY: the ship's manufacturer comes through telemetry.** Ship colours depend on it. See 5.1.
6. **VERIFY: exclusive fullscreen is detected.** See 8.3.

## Before you start

- [ ] Options > Comms, FOIP, VR & Head Tracking: **Game Telemetry = Yes**.
- [ ] Same page: **Game Telemetry Debug Info = Yes** (needed for the performance strip, later milestone).
- [ ] Same page: **Game Telemetry Actions = Yes** (only for the phone companion tests, later milestone).
- [ ] Keybindings: the overlay uses **Numpad 0–7**, and the game no longer receives those keys while the overlay runs. Move any game binds off them (Moose's emotes were on Numpad 1–7), or change the overlay keys in Settings.
- [ ] Display: start in your usual mode (Fullscreen). If 1.1 fails, switch Graphics > Window Mode to **Borderless** and carry on.
- [ ] Start the overlay: open a new PowerShell, `cd "<project folder>\app"`, then `npm run app`.

---

## 1. Connection and overlay window

### 1.1 Overlay visible over the game (VERIFY)
- **Setup:** in game, any location, your usual display mode.
- **Steps:** press Numpad 0.
- **Expected:** dashed panel outlines and an "Interact" bar appear over the game. Press Numpad 0 again: they go and the game has the mouse back.
- **VERIFY:** in Fullscreen the overlay may not show, or the game may minimise. Note which, then switch to Borderless.
- [ ] pass [ ] fail
  Notes:

### 1.2 Passphrase found automatically (VERIFY)
- **Setup:** game running, overlay running.
- **Steps:** tray icon > Settings….
- **Expected:** Connection says "Connected to Star Citizen (passphrase: game profile (LIVE))" with a green diamond.
- **VERIFY:** if it says no passphrase, paste it from the game's options page into Passphrase and press Enter (it saves by itself); it should then connect.
- [ ] pass [ ] fail
  Notes:

### 1.3 Click-through
- **Setup:** in game, overlay not in interact mode.
- **Steps:** click and aim in game where a panel would be.
- **Expected:** the game gets every click; the overlay never takes focus.
- [ ] pass [ ] fail
  Notes:

### 1.4 Fades in menus
- **Setup:** in game.
- **Steps:** open the pause menu (Esc). Later, watch a loading screen.
- **Expected:** the overlay fades out in the pause menu and on loading screens, and comes back after.
- [ ] pass [ ] fail
  Notes:

### 1.5 Hide-all hotkey
- **Steps:** press Numpad 1 twice.
- **Expected:** everything disappears, then comes back.
- [x] pass [ ] fail
  Notes: 2026-12-21 mock: looks good (Moose).

### 1.6 Drag and save panel positions
- **Steps:** Numpad 0, drag a panel, Numpad 0. Quit (tray > Quit) and start the overlay again.
- **Expected:** the panel stays where you put it.
- [ ] pass [ ] fail
  Notes:

## 2. Quantum travel

### 2.1 Quantum panel while aligning
- **Setup:** pilot seat, a route plotted.
- **Steps:** spool and align the quantum drive.
- **Expected:** panel on the right: "QT Aligning", destination, a filling bar.
- [ ] pass [ ] fail
  Notes:

### 2.2 Quantum panel while traveling
- **Steps:** jump.
- **Expected:** "Traveling", ETA counting down, local arrival clock time, distance. ETA and distance match the game's own HUD.
- [x] pass [ ] fail
  Notes: 2026-12-20, Corsair to Nyx I (4 min jump): panel and ETA matched telemetry. Arrive clock row removed at Moose's request.

### 2.3 On-foot timer after leaving the seat (VERIFY)
- **Setup:** a jump of at least 2 minutes.
- **Steps:** during the jump, leave the seat and walk around.
- **Expected:** a small timer top left: "QT → <destination> m:ss", counting down from the remaining ETA. At 1:00 it turns amber with "1 min to arrival · return to seat".
- **VERIFY:** the timer appears at all (the vehicle data must stop when you stand up), and it reaches zero when the game says you've arrived.
- [x] pass [ ] fail
  Notes: 2026-12-20 retest: bigger timer seen, pulses orange at 1 min. The separate "return to seat" alert duplicated it, so it is hidden while the timer shows.

### 2.4 Arrival banner on foot (VERIFY)
- **Steps:** stay on foot until the timer reaches zero.
- **Expected:** "Arrived at <place>" at the top centre, then "Location confirmed" within a few seconds.
- **VERIFY:** if it says "Should have arrived. Check your position" 30 s after zero although you did arrive, the destination name and the location name don't match. Note both names exactly.
- [x] pass [ ] fail
  Notes: 2026-12-20, Moose: "The arrival banner, it showed."

### 2.5 Sitting back down
- **Steps:** leave the seat mid-jump, then sit back down before arrival.
- **Expected:** the small timer goes and the full quantum panel shows the live ETA again.
- [ ] pass [ ] fail
  Notes:

### 2.6 Arrival banner while seated
- **Steps:** stay seated for a whole jump.
- **Expected:** "Arrived at <place>" at the top when the jump ends. Interrupt a jump (if you can): no banner.
- [x] pass [ ] fail
  Notes: 2026-12-20, arrived at Nyx I: "it did show up when I arrived."

## 3. Settings window

### 3.1 Change a hotkey
- **Steps:** Settings > click the Interact box > press Numpad 9 > Save. Try it in game.
- **Expected:** the new key works, the old one doesn't. "Reset to defaults" + Save puts Numpad 0 back.
- [ ] pass [ ] fail
  Notes:

### 3.2 Conflict warning
- **Steps:** give both hotkeys the same key.
- **Expected:** red "Already used by …", Save is greyed out.
- [ ] pass [ ] fail
  Notes:

### 3.3 Opacity
- **Steps:** drag the opacity slider.
- **Expected:** the overlay fades live; the value is kept after a restart.
- [ ] pass [ ] fail
  Notes:

## 4. Layouts per situation and the centre rule

### 4.1 Separate layouts on foot and in the pilot seat
- **Setup:** on foot, overlay running.
- **Steps:** Numpad 0, move the on-foot timer panel, Numpad 0. Sit in the pilot seat, Numpad 0: the bar says "Pilot layout". Move the quantum panel, Numpad 0. Stand up.
- **Expected:** each situation keeps its own positions; on foot shows the positions you set on foot.
- [ ] pass [ ] fail
  Notes:

### 4.2 Centre stays clear
- **Steps:** in interact mode, drag the quantum panel into the middle of the screen.
- **Expected:** a dashed "Keep the centre clear" box shows while dragging, the panel outline turns orange inside it, and on release the panel jumps sideways out of the middle. The arrival banner can still go top middle.
- [ ] pass [ ] fail
  Notes:

### 4.3 Mining / salvage / scanning layout
- **Setup:** a ship with a mining or salvage seat (or the scanning mode).
- **Steps:** switch to that mode and press Numpad 0.
- **Expected:** the bar says "Mining / salvage / scan layout"; positions set here don't affect the pilot layout.
- **VERIFY:** the telemetry reports the operator mode (mining, salvage or scanning) for your seat.
- [ ] pass [ ] fail
  Notes:

## 5. Colours and alerts

### 5.1 Colour follows the ship (VERIFY)
- **Setup:** Settings > Display > Colour follows the ship on.
- **Steps:** sit in ships from two makers (for example a Drake and an RSI ship), then stand up.
- **Expected:** the overlay takes the maker's colour while seated, and goes back to cyan on foot.
- **VERIFY:** the telemetry gives the manufacturer or a class name with a maker prefix (Settings > Display > Current ship shows it while seated).
- [x] pass [ ] fail
  Notes: 2026-12-20, Moose in a Drake Corsair: Drake yellow (after fixing dim colours staying cyan).

### 5.2 Your own colour for a ship
- **Steps:** while seated, Settings > Display: pick a colour, "Use for this ship", Save.
- **Expected:** the overlay uses your colour in that ship; "Remove" + Save puts the maker colour back.
- [ ] pass [ ] fail
  Notes:

### 5.3 Missile alert (VERIFY)
- **Setup:** in a ship, someone (a friend, or AI in a combat mission) locks and fires a missile.
- **Expected:** a red "Incoming missile" alert top right while the warning lasts.
- **VERIFY:** the missile annunciator in telemetry goes to a major state when a missile is incoming.
- [ ] pass [ ] fail
  Notes:

### 5.4 Alert-only mode
- **Steps:** press Numpad 3 during a quantum jump. Press it again.
- **Expected:** the quantum panel and info pop-ups disappear; alerts, the 1-minute warning and orange/red pop-ups still show. Second press brings everything back. The tray item does the same.
- [x] pass [ ] fail
  Notes: 2026-12-21 mock: looks good (Moose).

## 6. Event pop-ups (right side)

### 6.1 Money (quickest)
- **Steps:** buy or sell something, or finish a contract.
- **Expected:** "+N aUEC" (green) or "-N aUEC" on the right, gone after 6 s.
- [ ] pass [ ] fail
  Notes:

### 6.2 Armistice and jurisdiction
- **Steps:** fly out of a station's armistice zone, then into another planet's space.
- **Expected:** "Left armistice zone" (orange), later "Entered <name> jurisdiction"; "Entered armistice zone" (green) on return.
- **VERIFY:** the jurisdiction name changes when you cross into another one.
- [ ] pass [ ] fail
  Notes:

### 6.3 Downed, died, respawned
- **Expected:** red "Downed" and "You died", then "Respawned".
- [ ] pass [ ] fail
  Notes: 2026-12-20 21:40 (from telemetry, not watched): "Downed" and "You died" fired; no "Respawned" toast seen after the 21:41 respawn. Check next time.

### 6.4 CrimeStat (optional)
- **Expected:** red "CrimeStat N" when it rises, green when it drops or clears.
- [ ] pass [ ] fail
  Notes:

### 6.5 Quantum arrival pop-up
- **Expected:** green "Arrived at <place>" pop-up at the end of a jump, alongside the top banner.
- [ ] pass [ ] fail
  Notes:

## 7. Streamer mode and screen capture

### 7.1 Streamer mode
- **Steps:** press Numpad 7, then plot a jump and earn some money.
- **Expected:** destinations show "Hidden", the arrival banner says only "Arrived", no money pop-ups, jurisdiction pop-ups don't name the place.
- [x] pass [ ] fail
  Notes: 2026-12-21 mock: looks good (Moose).

### 7.2 Hide from screen capture
- **Steps:** Settings > Modes > Hide from screen capture, Save. Take a screenshot with Win+Shift+S, or record with OBS (display or game capture).
- **Expected:** you see the overlay on screen, but the screenshot or recording doesn't show it.
- [ ] pass [ ] fail
  Notes:

## 8. Startup and the game

### 8.1 One copy only
- **Steps:** with the overlay running, start it again (`npm run app` in a second window).
- **Expected:** no second overlay; the settings window of the running one opens.
- [ ] pass [ ] fail
  Notes:

### 8.2 Show only while Star Citizen runs
- **Setup:** Settings > Startup > Show only while Star Citizen runs (on by default). Start the overlay before the game.
- **Expected:** nothing on screen and Startup says "Star Citizen isn't running"; the overlay appears within a few seconds of the game starting, and hides when it closes.
- [ ] pass [ ] fail
  Notes:

### 8.3 Exclusive fullscreen hint (VERIFY)
- **Setup:** Window Mode = Fullscreen.
- **Steps:** play for a moment, then Alt+Tab out and open Settings.
- **Expected:** Settings > Connection shows the orange "exclusive fullscreen" note, and the overlay shows the same note on the left when you can see it.
- **VERIFY:** Windows reports the game's fullscreen as exclusive Direct3D. With Windows' fullscreen optimisations the game may count as borderless (and the overlay works), so no note is right then.
- [ ] pass [ ] fail
  Notes:

### 8.4 Start with Windows
- **Steps:** Settings > Startup > Start with Windows, Save. Sign out and back in.
- **Expected:** the tray icon is there after signing in. Untick + Save removes it again.
- **Note:** this works with the installed app (`npm run release`), not with `npm run app`.
- [ ] pass [ ] fail
  Notes:

## 9. Information panels

### 9.1 Location line (quickest)
- **Setup:** on foot in a station. Settings > Panels > Location line on.
- **Expected:** top left: "Stanton › planet › place" with a jurisdiction badge, a green "Armistice" badge inside the zone, and a red "CrimeStat N" badge if you have one.
- [ ] pass [ ] fail
  Notes:

### 9.2 Performance strip (VERIFY)
- **Setup:** in game Options: Game Telemetry Debug Info = Yes.
- **Expected:** a small line at the very top left: fps, gpu ms, ping, server fps, vram, shard name. With Debug Info off it disappears.
- **VERIFY:** the numbers roughly match the game's own `r_displayinfo` readout.
- [ ] pass [ ] fail
  Notes:

### 9.3 Arrival banner style
- **Setup:** Settings > Panels: "Arrival banner" on, style **Cinematic** (default).
- **Steps:** walk or fly from one named place to another (for example leave a station and land at an outpost). Then finish a quantum jump.
- **Expected:** about 2 s after the place changes, a large place name with "planet · system" under it fades in at the top middle and goes after ~6 s. After the jump: the same large style with "Location confirmed" (or "Check your position" in orange). Only one banner per arrival, never the small one and the large one together. Nothing during quantum travel; no repeat for the same place.
- **Then:** switch the style to **Simple** and repeat: the small "Arrived at <place>" banner shows instead, never the large title. Switch "Arrival banner" off: no banner at all.
- **VERIFY:** the location hierarchy changes at sensible moments (not flickering at zone edges).
- [ ] pass [ ] fail
  Notes:

### 9.4 Contract card (VERIFY)
- **Setup:** accept a contract with a time limit and track it in mobiGlas.
- **Expected:** left side: title, current objective, "done/total objectives" and a countdown. The countdown turns green at 10 min, orange at 5 min, red and blinking at 1 min; a red "Contract ends in …" alert shows in the last minute.
- **VERIFY:** the countdown matches mobiGlas. Untracking the contract hides the card.
- [ ] pass [ ] fail
  Notes:

### 9.5 Vitals strip
- **Setup:** Settings > Panels > On-foot vitals = Only when low (default).
- **Steps:** on foot, get hungry (or hurt). Then set it to Always, then Off.
- **Expected:** "Only when low" shows just the low rows (orange), "Always" shows all five, "Off" shows nothing. Never shown while seated.
- **VERIFY:** the game's hunger/thirst values are 0–100 like the panel assumes ("low" is 25% or less, health 60% or less).
- [x] pass [ ] fail
  Notes: 2026-12-20: hidden on foot with nothing low (hunger 76, thirst 44); "Always" shows the rows. Moose: "Yep, that shows."

### 9.6 Fuel range warning (VERIFY)
- **Setup:** Settings > Panels > Range warnings at 40%.
- **Steps:** fly with hydrogen at 40% or less.
- **Expected:** orange "Fuel N% · m:ss at this burn · distance" alert top right (red at half the setting). Time goes up when you ease off.
- **VERIFY:** the time left is about right (time it with a stopwatch).
- [ ] pass [ ] fail
  Notes:

### 9.7 Quantum fuel range (VERIFY)
- **Steps:** with quantum fuel at 40% or less, make a jump.
- **Expected:** orange "Quantum fuel N% · ≈X Gm of jumps" after the jump starts (the estimate needs some travel first).
- **VERIFY:** the estimate is plausible against the game's route planner.
- [ ] pass [ ] fail
  Notes:

### 9.8 Helmet-off warning (VERIFY)
- **Setup:** an airlock, or step outside on a moon without air, with your helmet off.
- **Expected:** red "Oxygen falling · put your helmet on" within a few seconds; it stops when the helmet is on.
- **VERIFY:** telemetry reports the air as not breathable and the blood oxygen falling without a helmet.
- [ ] pass [ ] fail
  Notes:

### 9.9 Memory warning
- **Setup:** Settings > Panels > Memory warning at, for testing, 20%.
- **Expected:** orange "Star Citizen uses N GB of M GB · restart when you can" within a few seconds. Set it back to 75% (or 0 to turn it off).
- [ ] pass [ ] fail
  Notes:

## 10. Session, Game.log, recap, notes, timers

### 10.1 Notes and checklists (quickest)
- **Steps:** press Numpad 5 (or tray > Notes and checklists). Press Numpad 0, type "Refuel" in the Notes box and press Enter, add "Buy medpens". Press Numpad 0 to go back to the game, then press Numpad 6.
- **Expected:** the Notes panel shows on the left in every context. Numpad 6 ticks "Refuel" (struck through, 1/2). In interact mode a click ticks or unticks, × removes, "Clear ticked" removes ticked items. The notes are still there after restarting the app.
- [x] pass [ ] fail
  Notes: 2026-12-21 mock: looks good (Moose).

### 10.2 Refinery timer
- **Steps:** at a refinery terminal, start a job. Press Numpad 0 and in Timers type a name and the time the terminal shows (for example "4h 12m", "35m" or "1:20"), then Add.
- **Expected:** the countdown shows bottom right and survives an app restart; at zero it shows a pulsing green "Ready". × removes it.
- **Note:** the game writes nothing about refinery jobs to Game.log or telemetry, so this timer is entered by hand.
- [x] pass [ ] fail
  Notes: 2026-12-21 mock: looks good (Moose).

### 10.3 Session recap (VERIFY)
- **Steps:** play at least a minute (complete a contract, buy or sell at a commodity terminal, refuel), then close the game.
- **Expected:** the Session recap window opens: net aUEC split into contracts, trading, upkeep and other, the wallet start and end, contracts done/failed/abandoned, quantum jumps, downs, deaths, time per activity and all-time playtime. Tray > Session recap… opens it any time (during play it shows the session so far).
- **VERIFY:** contract payouts land in Contracts (the "Contract Complete" log line comes near the payment) and terminal trades in Trading (needs a "Transaction Complete" line in Game.log). Anything unexplained shows as Upkeep (spent) or Other (earned).
- **VERIFY:** deaths count from telemetry (ActorDead); quantum jumps count arrivals.
- [ ] pass [ ] fail
  Notes:

### 10.4 All-time playtime (VERIFY)
- **Expected:** the recap's last panel shows hours played and "N sessions in the game's own logs, since <date>".
- **VERIFY:** the total looks believable. It adds up first-to-last time of each log in LIVE\logbackups plus Game.log, so play before the oldest kept log is missing.
- [ ] pass [ ] fail
  Notes:

### 10.5 Saved sessions
- **Expected:** after a recap, a file `session-<number>.json` is in `%APPDATA%\<app id>\sessions`. Sessions under a minute aren't saved.
- [ ] pass [ ] fail
  Notes:

## 11. Hauling mode

### 11.1 Turn it on (quickest)
- **Steps:** press Numpad 4 (or the Hauling quick switch in the hub) with no contract.
- **Expected:** nothing shows until a cargo contract is accepted (in interact mode the empty panel shows "Next stop" so it can be placed). Hub > Panels has "Hauling panel: always on" and "Hauling panel: show only with cargo contracts".
- [x] pass [ ] fail
  Notes: 2026-12-21 mock: Numpad 4 turned it on (Moose).

### 11.2 Contracts become stops (VERIFY)
- **Setup:** accept two or three hauling contracts (ideally sharing a pick-up place).
- **Expected:** the Hauling panel (left side when seated, right side on foot) shows "Next stop", then each stop with lettered, coloured lines "Load 16 SCU Medical Supplies" / "Drop 8 SCU Pressurized Ice". The legend lists each contract with its letter and SCU delivered/total. The contract card hides while the hauling panel shows.
- **VERIFY:** pick-up places appear. They come from the game's `CreateHaulingObjectiveHandler` lines, linked to the delivery by the cargo id inside both objective ids. If pick-ups are missing, the stop list still shows the drop-offs.
- **VERIFY:** place names in Game.log ("NB Int. Spaceport") match closely enough to the telemetry location names to tick pick-ups when you arrive.
- [x] pass [ ] fail
  Notes: 2026-12-21 mock, two contracts sharing Port Tressler: stops, letters and colours read right (Moose). Still to see with real contracts in game. The panel was easy to miss at first.

### 11.3 Auto-ticking and next stop
- **Steps:** fly to the pick-up, load, fly to a drop-off and deliver part, then all.
- **Expected:** pick-ups tick when you arrive at that place; drop-off amounts count down as the game's objective updates ("Deliver 8/16 SCU…"), and tick when complete. A green "Next stop: …" pop-up appears when the next stop changes. Finished contracts leave the list; "N done" counts finished stops.
- [ ] pass [ ] fail
  Notes:

### 11.4 Wrong destination
- **Steps:** with stops open, set a quantum route to a place that isn't any open stop.
- **Expected:** orange alert "Heading to X · next stop is Y". Routing to any open stop clears it.
- [ ] pass [ ] fail
  Notes:

### 11.5 Run profit
- **Expected:** the panel header shows the money made since the first cargo contract of the run (contract payouts minus fuel/repair/fines), and aUEC per hour after five minutes.
- **VERIFY:** matches what you earned (same matching as the session recap, section 10.3).
- [ ] pass [ ] fail
  Notes:

## 12. Commodity prices (UEX)

### 12.1 Permission prompt (quickest, no game needed)
- **Steps:** Settings > Panels, tick "Commodity prices (UEX)".
- **Expected:** the tick doesn't stick; an orange box asks first. "Keep it off" closes it with prices still off. "Allow internet use" ticks it; Save applies.
- [ ] pass [ ] fail
  Notes:

### 12.2 Token (optional)
- **Setup:** create a free app at uexcorp.space/api/apps and copy its token.
- **Steps:** paste it into "UEX token", Save.
- **Expected:** prices still load. **VERIFY:** the prices endpoint works without a token too (the UEX docs list no authorisation for it); the token is there in case UEX starts requiring one.
- [ ] pass [ ] fail
  Notes:

### 12.3 Trades at a terminal (VERIFY)
- **Setup:** prices on, game running, walk into a station or city with a commodity terminal.
- **Expected:** on foot, a "Trade" panel on the left (in the contract card's place) names the terminal and up to 3 commodities to buy here, each with profit per SCU and where to sell. Hidden while piloting, in alert-only mode and in streamer mode.
- **VERIFY:** the game's location names match UEX terminal names closely enough ("Port Tressler" ↔ "Admin - Port Tressler"). If the panel never shows, note the location line text and the terminal name you expected.
- [ ] pass [ ] fail
  Notes:

## 13. Star map from your game files

### 13.1 Map read (quickest, no game needed)
- **Steps:** start the app with the game installed (it need not run). Wait about 10 seconds.
- **Expected:** `starmap.json` appears in the app's data folder (`%APPDATA%\<app id>\`), about 1,000 places. The game folder is unchanged: only Data.p4k is opened, read-only.
- [ ] pass [ ] fail
  Notes:

### 13.2 Nearest refuel/repair (VERIFY)
- **Setup:** fly (pilot seat) away from any station.
- **Expected:** with fuel low, the fuel alert reads "… · refuel at <place> (<distance>)". The place is a real station or city with refuel/repair. In streamer mode the place is left out.
- **VERIFY:** the game's location names match the map's names (watch the location line). Positions ignore planet rotation, so distances can be off by a planet's size.
- [ ] pass [ ] fail
  Notes:

### 13.3 Route order by distance (VERIFY)
- **Setup:** accept hauling contracts with drop-offs at places far apart.
- **Expected:** the stop list goes nearest-first from where you are, always picking up before dropping off.
- [ ] pass [ ] fail
  Notes:

### 13.4 Hold plan (VERIFY)
- **Setup:** hauling mode on, sitting in a cargo ship (Hull A, C2, Caterpillar…) with two or more cargo contracts.
- **Expected:** under the stop list, the ship's name, free SCU and each cargo grid seen from above, one square per stack, coloured and lettered by contract. The contract delivered last fills the grids listed last; no stack mixes two contracts. Cargo that can't fit shows in orange ("N SCU won't fit").
- **VERIFY:** the grid shapes match the ship (read from your game files). The order of grids in the data may not match "front to back" in the ship; note which grid is which.
- [ ] pass [ ] fail
  Notes:

### 13.5 Panels don't overlap
- **Steps:** with hauling and notes both on, let the hauling list grow (several stops plus the hold grid).
- **Expected:** the notes panel moves down below it instead of being covered.
- [ ] pass [ ] fail
  Notes:

## 14. Minimal mode

### 14.1 Switching it on and off
- **Steps:** press Numpad 2, then use the tray menu "Minimal mode", then Settings > Display > "Minimal mode".
- **Expected:** each one switches it; the setting stays after a restart. Interact mode always shows the full panels so you can drag them; positions are the same in both modes.
- [x] pass [ ] fail
  Notes: 2026-12-21 mock: looks good (Moose).

### 14.2 Compact panels
- **Steps:** with minimal mode on, fly a quantum jump with a tracked contract, then turn hauling mode on with cargo contracts.
- **Expected:** one short line per panel, small text, no frames or brackets: quantum "→ Baijini · 2:41"; contract "4:12 · 2/5"; hauling only the next action ("B: Drop 8 SCU · Area18"); location the place name with a green shield in armistice and "CS2" in red with a CrimeStat; performance "fps · ms".
- [ ] pass [ ] fail
  Notes:

### 14.3 Alerts, toasts and banners
- **Steps:** let fuel run below the warning level; trigger a toast (enter armistice); finish a jump with the Simple and then the Cinematic banner style.
- **Expected:** alerts are short ("FUEL 12m") with an orange or red edge; toasts are smaller and one line; the Simple banner is one small line; the Cinematic title looks the same as in normal mode.
- [ ] pass [ ] fail
  Notes:

## 15. Phone companion (M6)

### 15.1 Turning it on and pairing
- **Setup:** the phone and the PC on the same home Wi-Fi.
- **Steps:** Settings › Phone companion: tick "Phone companion" and Save. If Windows asks, allow the app on **private** networks only. Scan the QR code with the phone's camera and enter the 6-digit PIN.
- **Expected:** the QR code, address and PIN show within a second or two. The phone shows "Connected" and the HUD cards. A wrong PIN says "Wrong PIN."; five wrong PINs lock pairing for a minute. The phone stays paired after closing and reopening the page.
- **VERIFY:** the address in Settings is the PC's Wi-Fi/LAN address (not a VPN or virtual adapter). If the phone can't open it, note the address shown and the PC's address from `ipconfig`.
- [x] pass [ ] fail
  Notes: 2026-12-21 mock: looks good (Moose).

### 15.2 Live HUD on the phone
- **Steps:** with the game running and connected, fly a quantum jump, then walk around.
- **Expected:** connection dot, current place, alerts, quantum destination and ETA, ship fuel and quantum fuel rings, on-foot vitals rings, the tracked contract and hauling stops, updating about twice a second. Streamer mode hides the same things as on the overlay.
- [x] pass [ ] fail
  Notes: 2026-12-21 mock: looks good (Moose).

### 15.3 Game action buttons (VERIFY)
- **Steps:** in a ship, tap "Lights" (or any listed action) once. Then tap the same button quickly several times.
- **Expected:** the buttons list the actions the game allows, grouped by category. One tap fires the action once, with a green flash. Taps faster than about three a second, or more than 30 a minute, are refused ("Slow down."). A refused or blocked action shows red with the game's reason (for example "filtered" in a menu).
- **VERIFY:** the action names and categories come from the game's own list and read sensibly. Holding a "hold" button for 2 s sends a 2 s hold when you let go (the action starts on release); note whether that works for the action you tried.
- [ ] pass [ ] fail
  Notes:

### 15.4 Off, new PIN and unpairing
- **Steps:** press "New PIN"; then "Unpair all phones"; then untick "Phone companion" and Save.
- **Expected:** a new PIN keeps paired phones working; "Unpair all phones" sends the phone back to the PIN screen; turning it off stops the server (the phone shows it lost the PC app). The overlay itself never shows action buttons.
- [ ] pass [ ] fail
  Notes:

## 16. Hotkeys inside the game and the overlay frame

### 16.1 Hotkeys while the game has focus
- **Steps:** in game (game window in front), press Numpad 0, then Numpad 0 again.
- **Expected:** interact mode turns on (mouse freed, "Interact" bar), then off with focus back on the game, and the game itself does nothing with the key. Works with NumLock on and off. Numpad 2 (minimal) and Numpad 3 (alert-only) also work in game. Turning off Settings › Hotkeys › "Hotkeys work inside the game" makes them work only outside the game.
- [x] pass [ ] fail
  Notes: 2026-12-20: Numpad 0 opens interact mode in game.

### 16.2 No window frame
- **Steps:** enter interact mode.
- **Expected:** no title bar, close/minimise buttons or border around the screen; only the HUD and the interact bar.
- [x] pass [ ] fail
  Notes: 2026-12-20: no frame or white strip after the style fixes.

### 16.3 No fuel warning while the engines are off
- **Steps:** sit in a ship that is powered off. Then power it on.
- **Expected:** while it's off, no fuel values and no "Fuel" or "Quantum fuel" warning. After power-on, fuel shows; a low-fuel warning can appear only after about 5 seconds, and only if the tank really is low.
- [x] pass [ ] fail
  Notes: 2026-12-20, Moose in the Corsair: "It's fixed." (Reactor on, engines off reads 0% fuel; now gated on the engines.)

### 16.4 Numpad 0 closes interact mode
- **Steps:** in game press Numpad 0, wait, press Numpad 0 again.
- **Expected:** the second press closes interact mode (no need to click Done), with NumLock on or off.
- [x] pass [ ] fail
  Notes: 2026-12-20: second press returns to the game.

### 16.5 UEX prices with the built-in token
- **Steps:** Settings > turn on "Commodity prices (UEX)" > Allow. Stand at a commodity terminal.
- **Expected:** no token field anywhere; best trades appear. Settings shows no UEX error.
- [ ] pass [ ] fail
  Notes:

### 16.6 Layout profiles in interact mode
- **Steps:** sit in the pilot seat, press Numpad 0. Click On foot, then Turret, then Pilot. Drag a panel in Pilot. Press Numpad 0, stand up, press Numpad 0 again.
- **Expected:** interact mode opens on "Editing PILOT layout" (the dot marks where you are). Each profile shows only its own panels, not all of them stacked. The dragged panel stays put when you're piloting. On foot, interact mode opens on "On foot".
- [x] pass [ ] fail
  Notes: 2026-12-20, Moose in game after trying interact mode: "Okay, this is good."

### 16.7 Shared perf position and Minimal in the interact bar
- **Steps:** Numpad 0, move the fps/ping line in the Pilot layout, switch to On foot. Click Minimal in the interact bar, click it again.
- **Expected:** the fps line shows an "All profiles" tag and sits in the same place in every profile. Minimal switches minimal mode on and off (the button lights while on).
- [x] pass [ ] fail
  Notes: 2026-12-20, Moose in game after trying interact mode: "Okay, this is good."

### 16.8 Panel switches, full opacity and a smaller bar in interact mode
- **Steps:** set Opacity below 100% in Settings. Press Numpad 0. Click "On" on the contract panel so it reads "Off". Press Numpad 0, then open it again and switch the panel back on.
- **Expected:** the overlay goes fully opaque while editing and back to your opacity after. The switched-off panel is hidden in the game for that layout only (the fps line switches for all layouts) and shows faded while editing. The interact bar is a short single row.
- [x] pass [ ] fail
  Notes: 2026-12-20, Moose in game after trying interact mode: "Okay, this is good."

### 16.9 Layout survives a restart
- **Steps:** move panels, quit the overlay from the tray, start it again.
- **Expected:** panels are where you left them. A fresh install starts with the fps line top right, quantum and alerts on the right, contract lower left.
- [ ] pass [ ] fail
  Notes:

### 16.10 Settings opens from the interact bar
- **Steps:** Numpad 0, click Settings.
- **Expected:** the full Settings window shows in front of the overlay and the game.
- [x] pass [ ] fail
  Notes: 2026-12-20, Moose in game: "It shows up." (Was blank before the async-command fix.)

### 16.11 How you died
- **Steps:** die in game (ship destroyed, shot, out of oxygen).
- **Expected:** after "You died", a red pop-up says how: "Your Drake Corsair was destroyed (collision)", "Killed by NAME (weapon, damage)" if the game log names the killer, "Suffocated", or "Cause not recorded by the game" after 8 s. Streamer mode shows "a player" instead of the name.
- **Note:** recent game builds write no killer names to Game.log, so a player kill usually shows only through the ship line or as not recorded.
- [ ] pass [ ] fail
  Notes:

### 16.12 App updates (after v0.1.1 is released)
- **Steps:** install v0.1.1. Open Settings › Updates: answer the question, click Check now. When a newer release exists, click Install and restart.
- **Expected:** the first time, Settings asks before checking at start. Check now says "You have the newest version" or "Version x is available"; the tray item reads "Update to x…" when one exists. Install downloads, checks the signature, installs without questions and restarts the app with your settings and layout kept. Nothing installs without the click.
- [ ] pass [ ] fail
  Notes:

### 16.13 The hub window
- **Steps:** open SC HUD Extras from the Start menu while it runs, then left-click the tray icon. Click through every page in the sidebar. On Home, click each quick switch and Edit layout; click Reset panel positions twice. Right-click the tray icon.
- **Expected:** one window opens (never two), on Home. Pages switch with a short fade. There is no Save button: every change applies at once and "Saved" flashes in the title bar. Quick switches change the overlay at once and show On/Off with your real hotkeys. Edit layout minimises the hub and turns on interact mode. Reset asks once ("Click again") before moving panels back. Sessions shows the last recap. The tray menu has only Open, Hide/show, Reconnect, Check for updates and Quit. Starting with Windows does not open the hub.
- [ ] pass [ ] fail
  Notes:

### 16.14 Phone deck
- **Steps:** with the phone paired and the game closed, open the phone page. Start Star Citizen and get into a ship's pilot seat; toggle lights and gear in game. Tap a few deck buttons. Get out and walk. Tap Edit: add a button, move one, change an icon, remove one, rename the Custom page. Reload the page. Turn the phone sideways.
- **Expected:** with the game closed, greyed buttons and "Buttons unlock when Star Citizen is running". Once in the game, the real buttons load by themselves. Lit buttons (On) match the game's lights, gear, doors and power. Each tap does the action once in game. With Auto on, the page switches to Flight in the seat and to On foot when you walk. Edits stay after a reload and show on a second paired phone. Sideways, deck and info sit side by side; upright, they are tabs.
- [ ] pass [ ] fail
  Notes:
