# Contributing

Thanks for helping. A few rules keep the overlay safe to use with Easy Anti-Cheat:

- Use only the official telemetry API, files the game writes to disk (read-only), and Windows process stats.
- No DLL injection, graphics hooks, game memory access, input simulation, or changes to game files.
- No CIG artwork, and no game data extracted from `Data.p4k` committed to the repository (it's read on the player's PC at run time).
- No personal paths, tokens or passphrases in code.

Before a pull request, run:

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets
cd app; npx tsc --noEmit; npx vitest run
```

Try changes against the fake game with `npm run app:mock` in `app/`. Keep changes small and follow the style of the code around them.

By contributing you agree your code is released under the MIT licence in [LICENSE](LICENSE).
