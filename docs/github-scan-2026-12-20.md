# More Star Citizen GitHub projects: what to add (scan of 2026-12-20)

Repos already in `references.md` were skipped. Since the 5.0 telemetry API came out this month, a lot of new projects use it. Most were made in December 2026 and have 0–16 stars, so they are young and unproven. Stars, licences and push dates come from GitHub search. Only READMEs were read, not the code.

**Heads-up:** a few of these already do much of what ours does: VerseKit (GPL, telemetry overlay, streamer mode, flight log), citizen-telemetry (Tauri, see-through HUD, phone QR pairing; non-commercial licence, ideas only) and scop-agent (MIT, tile overlay). Our edge is the no-redundancy HUD, colour by ship, and hauling mode.

## Recommended to add

| # | Idea | Source (licence) | Telemetry alone? |
|---|---|---|---|
| 1 | **Fake telemetry stream for testing** without the game, plus field definitions for sc-5.0.4 and a passphrase "doctor" check | [eugenebednik/sc-blackbox-mcp](https://github.com/eugenebednik/sc-blackbox-mcp) (MIT) | Dev tool only. A second test source next to the SDK mock. |
| 2 | **Star map data**: x/y/z for 1,804 places (Stanton, Pyro, Nyx). Gives distance to the next stop, better route order, and "nearest refuel / repair / clinic" (QuantumWake idea) | [StarCitizenWiki/scunpacked-data](https://github.com/StarCitizenWiki/scunpacked-data) (no licence, extracted game data) or extract it ourselves from the player's install with [diogotr7/StarBreaker](https://github.com/diogotr7/StarBreaker) (MIT, Rust) | Needs the data file. Telemetry gives the place name; the file gives coordinates. |
| 3 | **Ship rental countdown** and **refinery job timer** | [theseuscz-cmyk/sc-telemetry](https://github.com/theseuscz-cmyk/sc-telemetry) (MIT) | Needs Game.log. |
| 4 | **Session recap split by type**: trading / contracts / upkeep / refinery, plus an "expedition stopwatch" with named phases | same as 3 (MIT) | Telemetry wallet changes + Game.log. |
| 5 | **Memory-leak warning**: pop-up when the game's RAM keeps climbing | [Na0f3l/Sc-companion](https://github.com/Na0f3l/Sc-companion) (MIT) | Needs Windows process memory (easy with `sysinfo`, already in the stack). |
| 6 | **Each hauling contract gets its own letter and colour** on its pickups and drops | [Sammmy1036/Quantum](https://github.com/Sammmy1036/Quantum) (MIT) | Fits the hold plan; no new data. |
| 7 | **Death, kill and respawn pop-ups** from Game.log regexes | [DimmaDont/all-slain](https://github.com/DimmaDont/all-slain) (MIT, last update 2025-10, may need fixing), [peans99/QuantumWake](https://github.com/peans99/QuantumWake) (Apache-2.0) | Needs Game.log. |
| 8 | **Hauling log parser in Rust**: mission marker coordinates, objective matching by ID, commodity names from `global.ini`, route with SCU capacity splits | [clementvtrd/covalex-relay](https://github.com/clementvtrd/covalex-relay) (MIT, Rust; French UI, 2 weeks old) | Needs Game.log. Closest code match to our hauling mode. |
| 9 | **Passphrase re-read on every connect**, so a regenerated one is picked up | [scitizen-net/scop-agent](https://github.com/scitizen-net/scop-agent) (MIT) | Small upgrade to our auto-connect. |
| 10 | **Panel frames turn orange then red** as a value gets worse | citizen-telemetry (ideas only) | Yes. |
| 11 | **Helmet-off warning** when you're somewhere without air | [Xharig/VerseKit](https://github.com/Xharig/VerseKit) (GPL, idea only) | Likely yes; field not checked. |
| 12 | **OBS browser source**: a local page OBS can show, for streamers | [lawnd4rt/SeatDeck](https://github.com/lawnd4rt/SeatDeck) (ideas only) | Yes; reuses the phone web server. |
| 13 | **Local time / day or night** at the destination | [dydrmr/VerseTime](https://github.com/dydrmr/VerseTime) (GPL, idea only; not updated for Nyx) | Needs star map data (item 2). |

## Possible, but I'd hold off

- **Landing callouts** (500…10 m, "check gear"): pinadesignjp/sc-telemetry (GPL). Could be an optional sound cue, but the game already shows altitude.
- **Squad panel** (crewmates' health and hull): fleetyards/fy-overlay (GPL). Needs an online server, so data would leave the PC.
- **One launcher with a hotkey per tool**: SC-Toolbox (MIT). Less relevant since ours is one app.

## Skipped

Installers and Linux helpers, translation packs, HOTAS and binding tools, old Stream Deck plugins, abandoned data dumps (2016–2022), release-only repos with no source, OCR mining tools, the offline-play mod (anti-cheat and legal risk), and hardware cockpit bridges.

## Licence notes

- Copy with notice: QuantumWake (Apache-2.0); covalex-relay, sc-blackbox-mcp, scop-agent, all-slain, theseuscz sc-telemetry, Sc-companion, Quantum, StarBreaker (MIT).
- GPL (ideas only unless we go GPL): VerseKit, fy-overlay, VerseTime, pinadesignjp/sc-telemetry.
- Ideas only: citizen-telemetry, SeatDeck.
- No licence: scunpacked-data. Safer route is extracting from the player's own install with StarBreaker.
