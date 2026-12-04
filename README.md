# The Last Likeness

**The Last Likeness is a small, playable 3D melee-combat prototype.** You control a
primitive-built chibi fighter in a training yard, switch between first- and third-person
views, and practice sword attacks and shield blocks against training dummies. A main menu,
session-only settings, remappable controls, and a starting-equipment panel round out the
current game loop.

The repository also includes **World Maker**, a separate level-editor app for the game's
Yoleck level files. This is a prototype slice, not the planned pirate RPG: towns, ships,
quests, survival, progression, and other future systems are not implemented.

## What is included

- **Game:** a Bevy 3D training arena with player movement, mouse look, and toggleable camera views.
- **Combat:** sword attacks, shield blocking, dummy health and defeat, and hit feedback.
- **Equipment:** a panel for wearing or stowing the starting sword, shield, and loincloth.
- **Settings:** mouse sensitivity and input rebinding for the current session.
- **Graphics:** a session-only shadows toggle.
- **World Maker:** a standalone editor for terrain and level objects, with save/load support.
  Walls and doors are marked `[WIP]` and do not block movement.
- **Rendering:** procedural meshes and a level-authored sun with bloom and fog; no external art pack.

## Install and run

### Requirements

- Rust toolchain with Cargo
- Windows to use the included `.bat` scripts; direct Cargo commands can be used on other
  supported platforms.

Cargo downloads the Rust dependencies on the first build. From the repository root:

```batch
launch.bat
```

Or start the game directly:

```powershell
cargo run --bin bun-rust-game
```

Build without launching:

```powershell
cargo build --bin bun-rust-game
```

### Play controls

- **Move:** `W` / `A` / `S` / `D`
- **Run:** `Shift` (toggle)
- **Look:** mouse
- **Attack:** left mouse button
- **Block:** hold right mouse button
- **Toggle camera:** `C`
- **Equipment panel:** `I`
- **Release cursor:** `Esc`
- **Fullscreen:** `F12`

Controls can be rebound in Settings. Settings and bindings reset when the app closes. There is
currently no pause or return-to-menu path after entering Play.

### Edit the training ground

Run **World Maker** from the repository root:

```batch
tools\launch_map_builder.bat
```

Or run `cargo run --bin map-builder`. Open `assets/levels/training_ground.yol` in the Level
Editor, make changes, and save. The game loads that level when you choose Play. Press `F1` in
World Maker for its help; the corner mascot offers editor tips. Back up level files before
experiments, since saving overwrites the selected file.

## Technical notes

- **Engine:** Rust 2021, Bevy 0.14, and Bevy-Yoleck 0.22.
- **Game binary:** `src/main.rs` (`bun-rust-game`).
- **Editor binary:** `tools/map_builder/main.rs` (`map-builder`).
- **Level data:** Yoleck files under `assets/levels/`; Play currently loads
  `training_ground.yol`.
- **Build/check:** `cargo build`, `cargo check`, and `cargo fmt --check`.
- **Independent template:** the repository retains an unrelated Bun TypeScript CLI template.
  With Bun installed, `build.bat` builds it to `dist/app.exe`; it is not part of the game.
- **Project documentation:** [architecture](docs/ARCHITECTURE.md),
  [map pipeline](docs/MAP_PIPELINE.md), [current status](docs/SUMMARY.md), and
  [story and systems design gate](docs/STORY_SYSTEMS.md).
