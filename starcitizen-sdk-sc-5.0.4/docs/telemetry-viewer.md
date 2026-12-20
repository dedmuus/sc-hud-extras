# Telemetry Viewer

The Telemetry Viewer is a Windows desktop application. It connects to
the telemetry service of your game client and shows the live data in a
dashboard and in a raw data view.

The viewer is also a reference client. Its source code shows how to
read the telemetry stream and how to trigger game actions.

## Run the viewer

1. Turn on the telemetry service in the game. See
   [Turn on the telemetry service](telemetry-service.md#turn-on-the-telemetry-service).
2. In the game, copy the telemetry passphrase: click **Game Telemetry
   Passphrase** in **Options > Comms, FOIP, VR & Head Tracking**.
3. Run `telemetry-viewer.exe`. Download it from
   [Releases](https://github.com/cig-oss/starcitizen-sdk/releases), or
   build it. See [Build the viewer](#build-the-viewer).
4. Enter the address of the service. The default address is
   `127.0.0.1:2942`.
5. Paste the passphrase and connect. The field hides the passphrase. To
   see it, click **Show**.

The viewer stores the passphrase with its other settings. To change the
passphrase later, click **Passphrase** in the top bar. The viewer then
reconnects with the new passphrase.

If the game rejects the passphrase, the viewer doesn't reconnect. Copy
the passphrase from the game again and paste it.

The viewer requires the Microsoft Edge WebView2 Runtime. Windows 10 and
Windows 11 usually include it.

### Command-line options

| Option | Description |
|---|---|
| `--connect`, `-c` | Connect at startup to the default address. |
| `--endpoint <host:port>`, `-e <host:port>` | Connect at startup to this address. |
| `--host <host>` | Connect at startup to this host, on port 2942 unless you also give `--port`. |
| `--port <port>`, `-p <port>` | Connect at startup to this port, on `127.0.0.1` unless you also give `--host`. |

A connection at startup uses the stored passphrase. If no passphrase is
stored, the viewer asks for one.

## Source layout

| Path | Contents |
|---|---|
| `tools/telemetry-viewer/src/` | Frontend: TypeScript, Vite and Tailwind CSS. |
| `tools/telemetry-viewer/src/dashboard/` | Dashboard panels (`modules/`) and drawing widgets (`widgets/`). |
| `tools/telemetry-viewer/src/rawdata/` | Raw data tree and charts. |
| `tools/telemetry-viewer/src/fields.ts` | `fieldText` and `fieldBare`: the catalog text of a field in a frame, with or without the unit. |
| `tools/telemetry-viewer/src-tauri/src/grpc.rs` | gRPC client and stream handling. |
| `tools/telemetry-viewer/src-tauri/src/types.rs` | Conversion of protobuf messages to the JSON that the frontend receives. |
| `tools/telemetry-viewer/src-tauri/src/catalog.rs` | Adds a catalog reading for each field to each frame, and provides the `get_field_catalog` command. |
| `tools/telemetry-viewer/src-tauri/build.rs` | Runs `tauri-build` only. The SDK crates compile the schemas. |

The viewer uses the SDK crates `sc-telemetry-proto`,
`sc-telemetry-client` and `sc-field-catalog` as path dependencies. See
[Rust crates](rust-crates.md). The dashboard shows each value that has
a catalog field with the catalog text. The StarDeck Stream Deck plugin
uses the same catalog, so the two tools show a value the same way.

Data flow:

1. The frontend calls the `connect` Tauri command with an address and
   the passphrase.
2. The Rust backend opens a `TelemetryStream` call to the game. Every
   call sends the passphrase.
3. The backend converts each frame to JSON and adds a catalog reading
   for each catalog field that has data in the frame. A reading holds
   the formatted text, the text without the unit, and the number.
4. The backend keeps only the newest frame. The frontend gets it with
   the `get_latest_frame` command, once for each display refresh.
5. The frontend updates the dashboard and the raw data view.

## Build the viewer

### Prerequisites

- Node.js 22 or later, and npm
- Rust stable toolchain with the `x86_64-pc-windows-msvc` target
- Protocol Buffers compiler (`protoc`) on your `PATH`
- On Windows: Visual Studio Build Tools with the C++ workload
- To build on Linux for Windows: `cargo-xwin` and LLVM

### Build on Windows

From `tools/telemetry-viewer/`:

```
npm ci
npm run build:release
```

The build writes the executable to
`tools/telemetry-viewer/src-tauri/target/x86_64-pc-windows-msvc/release/telemetry-viewer.exe`.

### Build on Linux for Windows

From `tools/telemetry-viewer/`:

```
npm ci
npm run build:release:xwin
```

`clang-cl` and `lld-link` from LLVM must be on your `PATH`.

### Development mode

To run the viewer with live reload of the frontend, install the Tauri
CLI (`cargo install tauri-cli`). Then, from `tools/telemetry-viewer/`,
run `cargo tauri dev`. The Tauri CLI starts the Vite server for you.
