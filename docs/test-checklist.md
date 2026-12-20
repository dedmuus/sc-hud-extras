# In-game test checklist

Run this in one go once every milestone is built. Work top to bottom: the riskiest assumptions come first,
then each feature with its quickest checks first. Tick a box and write notes under any item that fails.

Items marked **VERIFY** rest on something we couldn't confirm without the game. The note says what to look at.

## Riskiest assumptions (test these first)

1. **VERIFY: the overlay shows over the game in your display mode.** Fullscreen may hide it; Borderless always works. See 1.1.
2. **VERIFY: the quantum destination name matches the location name you get after arriving.** The on-foot arrival is confirmed by comparing them. See 2.4.
3. **VERIFY: the vehicle data disappears when you leave the seat, and the ETA is in seconds of game time.** The on-foot timer depends on it. See 2.3.
4. **VERIFY: the passphrase is read from your game profile.** See 1.2.

## Before you start

- [ ] Options > Comms, FOIP, VR & Head Tracking: **Game Telemetry = Yes**.
- [ ] Same page: **Game Telemetry Debug Info = Yes** (needed for the performance strip, later milestone).
- [ ] Same page: **Game Telemetry Actions = Yes** (only for the phone companion tests, later milestone).
- [ ] Keybindings: make sure **Ctrl+Shift+O** and **Ctrl+Shift+F10** aren't bound in the game (a global hotkey takes the key away from the game).
- [ ] Display: start in your usual mode (Fullscreen). If 1.1 fails, switch Graphics > Window Mode to **Borderless** and carry on.
- [ ] Start the overlay: open a new PowerShell, `cd "C:\ai app by me\Star Citizen Telemetry app\app"`, then `npm run app`.

---

## 1. Connection and overlay window

### 1.1 Overlay visible over the game (VERIFY)
- **Setup:** in game, any location, your usual display mode.
- **Steps:** press Ctrl+Shift+O.
- **Expected:** dashed panel outlines and an "Interact" bar appear over the game. Press Ctrl+Shift+O again: they go and the game has the mouse back.
- **VERIFY:** in Fullscreen the overlay may not show, or the game may minimise. Note which, then switch to Borderless.
- [ ] pass [ ] fail
  Notes:

### 1.2 Passphrase found automatically (VERIFY)
- **Setup:** game running, overlay running.
- **Steps:** tray icon > Settings….
- **Expected:** Connection says "Connected to Star Citizen (passphrase: game profile (LIVE))" with a green diamond.
- **VERIFY:** if it says no passphrase, paste it from the game's options page into Passphrase and click Save; it should then connect.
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
- **Steps:** press Ctrl+Shift+F10 twice.
- **Expected:** everything disappears, then comes back.
- [ ] pass [ ] fail
  Notes:

### 1.6 Drag and save panel positions
- **Steps:** Ctrl+Shift+O, drag a panel, Ctrl+Shift+O. Quit (tray > Quit) and start the overlay again.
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
- [ ] pass [ ] fail
  Notes:

### 2.3 On-foot timer after leaving the seat (VERIFY)
- **Setup:** a jump of at least 2 minutes.
- **Steps:** during the jump, leave the seat and walk around.
- **Expected:** a small timer top left: "QT → <destination> m:ss", counting down from the remaining ETA. At 1:00 it turns amber with "1 min to arrival · return to seat".
- **VERIFY:** the timer appears at all (the vehicle data must stop when you stand up), and it reaches zero when the game says you've arrived.
- [ ] pass [ ] fail
  Notes:

### 2.4 Arrival banner on foot (VERIFY)
- **Steps:** stay on foot until the timer reaches zero.
- **Expected:** "Arrived at <place>" at the top centre, then "Location confirmed" within a few seconds.
- **VERIFY:** if it says "Should have arrived. Check your position" 30 s after zero although you did arrive, the destination name and the location name don't match. Note both names exactly.
- [ ] pass [ ] fail
  Notes:

### 2.5 Sitting back down
- **Steps:** leave the seat mid-jump, then sit back down before arrival.
- **Expected:** the small timer goes and the full quantum panel shows the live ETA again.
- [ ] pass [ ] fail
  Notes:

### 2.6 Arrival banner while seated
- **Steps:** stay seated for a whole jump.
- **Expected:** "Arrived at <place>" at the top when the jump ends. Interrupt a jump (if you can): no banner.
- [ ] pass [ ] fail
  Notes:

## 3. Settings window

### 3.1 Change a hotkey
- **Steps:** Settings > click the Interact box > press Ctrl+Shift+P > Save. Try it in game.
- **Expected:** the new key works, the old one doesn't. "Reset to defaults" + Save puts Ctrl+Shift+O back.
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
