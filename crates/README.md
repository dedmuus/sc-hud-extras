# Vendored Star Citizen SDK crates

These four crates are copied unchanged from the official Star Citizen SDK 5.0.4
(`starcitizen-sdk-sc-5.0.4/crates/`, source: https://github.com/cig-oss/starcitizen-sdk),
the same way StarDeck vendors them:

- `sc-telemetry-proto`: the `.proto` schemas and generated Rust types
- `sc-telemetry-client`: connect, stream frames, reconnect
- `sc-telemetry-mock`: fake game server for tests and `--mock`
- `sc-field-catalog`: field labels, units and formatters

They are covered by the Star Citizen Developer Terms and Licence in
[`LICENSE-CIG`](LICENSE-CIG), with the notices in [`NOTICE-CIG`](NOTICE-CIG)
and the licence texts in [`LICENSES/`](LICENSES).

## Changes from the SDK

- The crates' source files are unchanged.
- Their `*.workspace = true` keys now resolve against this project's root
  `Cargo.toml`, whose `[workspace.package]` and `[workspace.dependencies]`
  repeat the SDK's values. `license-file` points at `crates/LICENSE-CIG`.

`hud-core` is this project's own crate, not part of the SDK.
