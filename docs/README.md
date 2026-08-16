<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Bun & Rust Hybrid Workspace

A dual-technology hybrid workspace featuring a high-performance **Rust 3D Action Game** powered by Bevy 0.14 and a **Bun TypeScript CLI Standalone App**.

[AMENDED 2026-08-15]: Maps are authored with `cargo run --bin map-builder` and stored in
`assets/levels/`. The game loads `training_ground.yol` on Play.
[AMENDED 2026-08-15]: The builder window is titled World Maker. Press F1 for in-app help.
[AMENDED 2026-08-15]: World Maker includes Skelly, a corner mascot with map tips.
He is not a placeable and does not appear in Play.

[AMENDED 2026-08-15]: Current implementation summary:

- The game home screen is **Play / Settings / Quit**.
- Gameplay options and remappable keybinds share one two-column **Settings** screen.
- The player is a primitive-built chibi fighter with tan skin, brown hair, a linen loincloth,
  sword, and shield. Older armor, helmet, cape, and separate Keybinds-screen descriptions below
  are historical.
- `launch.bat` runs `cargo run`; `build_rust.bat` runs `cargo build`.
- The Bun CLI remains available through `build.bat`, which creates `dist/app.exe`.
- Current Rust modules also include `bindings.rs`, `constants.rs`, `menu_widgets.rs`, and
  `player.rs`. `map.rs` is currently unused.
- `Cargo.toml` requests Bevy `0.14.0`; `Cargo.lock` currently resolves `0.14.2`.
  [AMENDED 2026-08-15]: `src/map.rs` was replaced by `src/map/`. Play loads `training_ground.yol`,
  including a `Sun` that drives lighting. `src/map/sun.rs` builds the disc and key light.

---

## 📋 Table of Contents

- [Prerequisites](#-prerequisites)
- [🎮 Rust 3D Bevy Game — "The Last Likeness"](#-rust-3d-bevy-game--the-last-likeness)
  - [Key Features](#key-features)
  - [Controls](#controls)
  - [Rust Build & Launch Scripts](#rust-build--launch-scripts)
- [⚡ Bun Standalone CLI App](#-bun-standalone-cli-app)
  - [Key Features](#key-features-1)
  - [Bun Build & Launch Scripts](#bun-build--launch-scripts)
- [📂 Project Structure](#-project-structure)

---

## 🛠️ Prerequisites

Ensure you have the following installed on your system:

* **Rust & Cargo**: 1.75+ (Install via [rustup.rs](https://rustup.rs/))
* **Bun**: v1.0+ (Install via `powershell -c "irm bun.sh/install.ps1 | iex"`)

---

## 🎮 Rust 3D Bevy Game — "The Last Likeness"

A 3D Victorian-gilt action game with third-person / first-person combat built on **Bevy 0.14**.

[AMENDED 2026-08-15]: Renamed from "Green Hands, Red Shirt". Menu restyled as a velvet parlour portrait-card.

[AMENDED 2026-08-15]: Home is Play / Settings / Keybinds / Quit on a dark gilt card. Settings and Keybinds are separate screens. Keybinds are remappable. Labels in plain English.

[AMENDED 2026-08-15]: Home is now Play / Settings / Quit in a worn, stacked gilt frame on soot-black velvet. Keybinds moved inside the two-column Settings panel.

### Key Features

* **Main Menu System**: Centered cream portrait-card on velvet, double gilt frame, corner ticks, letterspaced title, and a quiet atelier ledger for settings:
  * **The Eye**: Slow (`0.001`), Moderate (`0.002`), Keen (`0.004`)
  * **The Pace**: Measured (`6.0`), Swift (`10.0`)
  * **The Lamp**: Lit or Darkened (directional shadow mapping)
  [AMENDED 2026-08-15]: Replaced the ledger dump. Home = Play / Settings / Keybinds / Quit. Settings = Look Sensitivity, Walk Speed, Shadows. Keybinds = click to rebind (Look stays Mouse).
  [AMENDED 2026-08-15]: Walk Speed option removed. Run is a Shift keybind (toggle). Settings options are Look Sensitivity and Shadows.
  [AMENDED 2026-08-15]: Settings now combines plain-English options and remappable keybinds in one framed panel. Selected options use tarnished-brass chips.
* **Procedural Arena**: 40x40 checkerboard battleground with alternating light and dark green grass tiles.
* **Warrior Player Model**: 15+ primitive composite model featuring:
  * Bronze breastplate and Corinthian helmet with red plume crest
  * Leather pteruges (skirt), greaves, and sandals
  * Flowing red cape
  * Detailed gladius sword (fuller, cross-guard, pommel) and round shield (rim, boss)
* **Toggleable Camera System**: Seamlessly switch between **3rd-Person** over-the-shoulder and **1st-Person** perspective (`C` key) with smooth lerp positioning. Player model automatically hides in 1st-person view.
* **Combat Mechanics**:
  * **Sword Swing**: Left-click triggers wind-up and arc strike animation (`3.3s` speed).
  * **Shield Block**: Right-click brings shield forward and reduces movement speed by 50%.
* **Dynamic Hit Feedback & Impact Systems**:
  * **Spark Burst**: 8-particle golden spark explosion on melee contact.
  * **Flash Overlay**: White emissive material flash (0.15s) on hit target with per-instance materials.
  * **Floating Damage**: Damage numbers ("25") pop up, rise, and fade away.
  * **Screen Shake**: Dynamic camera trauma on hit, decaying smoothly over ~1s.
* **In-Game HUD**: Bottom-centered dynamic player health bar UI overlay.
* **Death Animation**: Dummies sink into the ground and shrink over 0.8s upon health depletion before despawning.
* **Training Dummies**: 3 detailed combat targets complete with wooden cross-base, straw torso with rope bindings, burlap sack head, iron pot helmet, painted target ring, and cross-stitch face.
* **Optimized Dev Profile**: Pre-configured `Cargo.toml` with `opt-level = 1` for fast iteration on game code and `opt-level = 3` for external dependencies (e.g. Bevy).

### Controls

| Action | Control | Description |
| :--- | :--- | :--- |
| **Move** | `W` `A` `S` `D` | Directional movement |
| **Run** | `Shift` | Toggle run (default) |
| **Look** | Mouse | Camera orientation (cursor locked) |
| **Toggle Camera** | `C` | Switch 1st / 3rd Person |
| **Attack** | Left Click | Sword swing strike |
| **Block** | Right Click (Hold) | Shield block stance (halves movement speed) |
| **Release Cursor** | `Esc` | Unlock mouse cursor |
| **Lock Cursor** | Left Click | Re-lock mouse cursor |
| **Fullscreen** | `F12` | Toggle Borderless Fullscreen |

[AMENDED 2026-08-15]: Table values are defaults. Change them in **Keybinds**. Look is always mouse.

[AMENDED 2026-08-15]: Open **Settings → Keybinds** to change defaults.

### Rust Build & Launch Scripts

* `build_rust.bat` — Executes `cargo build` to compile the Bevy game.
* `launch_rust.bat` — Executes `cargo run` to compile and launch the Bevy game executable.
  [AMENDED 2026-08-15]: Removed. `launch.bat` now runs the game (`cargo run`).

---

## ⚡ Bun Standalone CLI App

A TypeScript CLI application compiled into a single self-contained `.exe` binary using Bun's native compiler (`bun build --compile`).

### Key Features

* **ANSI Color Output**: Formatted console UI with bright green, cyan, magenta, and yellow themes.
* **System Diagnostics**: Displays Bun version, host OS platform (`process.platform`), architecture (`process.arch`), and current timestamp.
* **Interactive Prompt**: CLI readline prompt awaiting user exit confirmation.
* **Zero External Runtime**: Compiles into a standalone executable (`dist/app.exe`) requiring no Node.js or Bun pre-installed on target machine.

### Bun Build & Launch Scripts

* `build.bat` — Runs `bun install` and compiles `src/index.ts` to `dist/app.exe`.
* `launch.bat` — Builds `dist/app.exe` (if missing) and executes the compiled app.
  [AMENDED 2026-08-15]: `launch.bat` now starts **The Last Likeness** (`cargo run`). Bun CLI has no dedicated launch script; use `build.bat` then `dist/app.exe`.

---

## 📦 Software Bill of Materials (SBOM)

| Component | Type | Version | Description |
| :--- | :--- | :--- | :--- |
| **bun-rust-game** | Rust Application | `0.1.0` | Main 3D Action Game executable |
| **bevy** | Rust Crate | `0.14.0` | Data-driven game engine used for the game |
| **Rust / Cargo** | Toolchain | `1.75+` (Edition 2021) | Rust compiler and package manager |
| **bun-template-app** | Bun Application | `1.0.0` | Standalone CLI app executable |
| **bun-types** | npm Package | `latest` | TypeScript definitions for Bun API |
| **Bun** | Toolchain/Runtime | `v1.0+` | JavaScript/TypeScript runtime and compiler |

---

## 📂 Project Structure

Ensure `agents.md` is kept updated following the skill priority order. The `/caveman` skill should always be used first when starting any task.

```
bun-rust/
├── README.md             <- Project documentation
├── Cargo.toml            <- Rust dependencies & Bevy build profiles
├── Cargo.lock            <- Locked Rust dependencies
├── package.json          <- Bun package metadata & dependencies
├── bun.lock              <- Locked Bun dependencies
├── tsconfig.json         <- TypeScript configuration
├── build.bat             <- Batch script: Compile Bun TS -> dist/app.exe
├── launch.bat            <- Batch script: Run dist/app.exe
├── build_rust.bat        <- Batch script: cargo build
├── launch_rust.bat       <- Batch script: cargo run
├── dist/                 <- Output folder for compiled Bun app (.exe)
├── target/               <- Output folder for Rust build artifacts
└── src/
    ├── index.ts          <- Bun TypeScript CLI entry point
    ├── main.rs           <- Bevy game entry point & plugin pipeline
    ├── types.rs          <- Components, resources, states, & enums
    ├── menu.rs           <- Main menu UI & settings panel system
    ├── game.rs           <- World setup, terrain, player model, camera & HUD
    └── combat.rs         <- Melee combat, animations, hit detection & VFX
```

[AMENDED 2026-08-15]: `launch.bat` now runs the Bevy game (`cargo run`). `launch_rust.bat` deleted. Tree above still shows the old names.

[AMENDED 2026-08-15]: Added `src/bindings.rs` (keybind map + capture). Menu states: MainMenu, Settings, Keybinds.

[AMENDED 2026-08-15]: Removed the Keybinds state. Current menu states are MainMenu and Settings; reusable frame/layout builders live in `src/menu_widgets.rs`.

[AMENDED 2026-08-15]: `src/map/sun.rs` is the sun mesh and play-mode key light. `game.rs` no
longer builds terrain or a hardcoded sun; those come from `assets/levels/training_ground.yol`.

