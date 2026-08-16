<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Architecture

**Updated:** 2026-08-15

[AMENDED 2026-08-15]: The crate is now a library plus two binaries. `src/map/` loads
`assets/levels/training_ground.yol` on Play. `tools/map_builder` edits those files.
`OnExit(InGame)` despawns `GameEntity` roots so Play can be used again without
duplicating the world.

## Runtime shape

The game is one Bevy application. `main.rs` initializes resources, registers state transitions, and
schedules systems. Shared ECS data lives in `types.rs`; feature modules own setup and update
systems.

```mermaid
flowchart LR
    MainMenu --> Settings
    Settings --> MainMenu
    MainMenu --> InGame
```

There is currently no transition from `InGame` back to a menu. Entering `InGame` creates the arena,
player, dummies, lighting, camera, and HUD as entities marked with `GameEntity`.

## Module responsibilities

```mermaid
flowchart TD
    Main[main.rs] --> Menu[menu.rs]
    Main --> Game[game.rs]
    Main --> Player[player.rs]
    Main --> Combat[combat.rs]
    Main --> Bindings[bindings.rs]
    Menu --> Widgets[menu_widgets.rs]
    Game --> Player
    Player --> Bindings
    Combat --> Bindings
    Shared[types.rs and constants.rs] --> Menu
    Shared --> Game
    Shared --> Player
    Shared --> Combat
```

- `main.rs`: application composition and state-specific schedules.
- `types.rs`: shared components, resources, settings, and state enums.
- `constants.rs`: tuning values and color/material definitions.
- `menu.rs`: state navigation and settings/keybind interactions.
- `menu_widgets.rs`: construction helpers for the gilt UI.
- `bindings.rs`: action-to-input mapping and rebinding.
- `game.rs`: world setup, dummies, light, HUD, cursor, and screen-shake decay.
- `player.rs`: procedural player geometry, movement, look, and camera systems.
- `combat.rs`: attack/block state, hit windows, damage, effects, and cleanup.

`map.rs` is not declared by `main.rs` and is not part of the runtime.

[AMENDED 2026-08-15]: `src/map.rs` was replaced by `src/map/` (schema, populate, loading,
editor). Terrain, dummies, and the player spawn come from the Yoleck level file.
`game.rs` now only sets lighting, camera, HUD, and cursor. Dummy visuals live in
`src/dummy.rs`. The map builder binary is `tools/map_builder/main.rs`.

## Input and combat flow

```mermaid
flowchart LR
    Device[Keyboard and mouse] --> KeyBindings
    KeyBindings --> PlayerSystems[Movement, look, camera]
    KeyBindings --> CombatInput[Attack and block]
    CombatInput --> PlayerState
    PlayerState --> HitDetection
    HitDetection --> DummyHealth
    HitDetection --> Feedback[Sparks, text, shake]
    DummyHealth --> DeathAnimation
```

Bindings are stored in a Bevy resource and exist only for the process lifetime. Assigning an input
already used by another action swaps the two bindings.

## Rendering and assets

The game currently uses procedural Bevy meshes, standard materials, default fonts, and no external
art assets. Player parts and training dummies are assembled as child entities.

[AMENDED 2026-08-15]: Level layout is an external `.yol` asset. Meshes remain procedural in Phase 1.

## Map builder

```mermaid
flowchart LR
    Builder[map-builder] --> LevelFile[assets/levels]
    LevelFile --> Game[bun-rust-game]
    LevelFile --> Editor[Yoleck editor]
```

## Secondary Bun application

`src/index.ts`, `package.json`, `bun.lock`, and `build.bat` form an independent CLI build path:

```mermaid
flowchart LR
    Index[src/index.ts] --> BunBuild[bun build compile]
    BunBuild --> Exe[dist/app.exe]
```

This path does not communicate with or package the Rust game.
