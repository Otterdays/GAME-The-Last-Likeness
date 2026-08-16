# The Last Likeness

A small 3D action-game prototype built with Rust and Bevy. It features a primitive-built chibi
fighter, third- and first-person cameras, remappable controls, shield blocking, sword combat, and
training-dummy hit feedback.

[AMENDED 2026-08-15]: The training ground has a sky sun. It is the Play-mode key light.

## Run

Requirements:

- Rust and Cargo
- Windows for the included batch scripts

Start the game:

```batch
launch.bat
```

Or run it directly:

```powershell
cargo run
```

Use `build_rust.bat` or `cargo build` for a build without launching.

Map builder:

```batch
tools\launch_map_builder.bat
```

or `cargo run --bin map-builder`. The window is titled World Maker; press `F1` for
in-app help. Skelly (mini skeleton) sits in the corner with tips; he is not saved
into the level. Levels save to `assets/levels/`. See
[`docs/MAP_PIPELINE.md`](docs/MAP_PIPELINE.md).

## Default controls

- Move: `W`, `A`, `S`, `D`
- Run: `Shift` (toggle)
- Look: mouse
- Attack: left mouse button
- Block: right mouse button
- Toggle camera: `C`
- Release cursor: `Esc`
- Fullscreen: `F12`

Gameplay bindings can be changed from Settings. Changes last for the current session.

## Workspace notes

The repository also contains a dormant Bun TypeScript CLI template. Run `build.bat` to compile it
to `dist/app.exe`; it is not part of the game runtime.

Project status, architecture, dependencies, and active work are documented in
[`docs/SUMMARY.md`](docs/SUMMARY.md). Official web references (engine, crates, audits)
are in [`docs/SOURCE_OF_TRUTH.md`](docs/SOURCE_OF_TRUTH.md).
