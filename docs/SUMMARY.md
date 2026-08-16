<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Project Summary

**Updated:** 2026-08-15

[AMENDED 2026-08-15]: World Maker has Skelly, a Clippy-style mini skeleton in the
corner with contextual map tips. Editor chrome only — not a placeable, not in Play.

[AMENDED 2026-08-15]: Map builder presents as World Maker (`tools/map_builder/ui.rs`):
HUD, F1 help, place palette, brush shortcuts, inspector blurbs. Walls/doors are `[WIP]`.

[AMENDED 2026-08-15]: Equipment keybind (default `I`) and in-game paper-doll menu.
Starting kit can be stowed and worn. See [STORY_SYSTEMS.md](STORY_SYSTEMS.md).

[AMENDED 2026-08-15]: Incomplete or placeholder surfaces that could look finished
must show a visible `[WIP]` badge. Rule lives in `agents.md`.

[AMENDED 2026-08-15]: Training ground has a Yoleck `Sun`. Play uses it as the key light
with HDR bloom and sky fog. See `src/map/sun.rs`.

[AMENDED 2026-08-15]: Design intent for the pirate / survival / RPG / GW1-henchmen direction
lives in [STORY_SYSTEMS.md](STORY_SYSTEMS.md). That file is a gate: do not add player-facing
systems unless they are SHIPPED or the user explicitly asks to build them.

[AMENDED 2026-08-15]: Official web links live in [SOURCE_OF_TRUTH.md](SOURCE_OF_TRUTH.md).
Agents look there before searching.

[AMENDED 2026-08-15]: Play loads `assets/levels/training_ground.yol`. A standalone
map builder lives under `tools/`. See [MAP_PIPELINE.md](MAP_PIPELINE.md).

## Status

The Last Likeness is a playable Bevy 0.14 training-arena prototype. The current vertical slice has:

- A primitive-built chibi player with sword, shield, and linen loincloth.
- Third-person and first-person cameras with mouse look.
- Movement, blocking, sword attacks, dummy health, death animation, sparks, damage text, and
  screen shake.
- A gilt-styled home screen and a combined Settings/keybind screen.
- Session-only graphics, movement, sensitivity, and binding configuration.
- An in-game Equipment panel (default `I`) for the starting loincloth, sword, and shield.
- A sky sun in the training ground that drives play-mode lighting.

The workspace also contains a standalone Bun CLI template. It builds independently and is not used
by the game.

## Run and build

| Goal | Command |
| --- | --- |
| Run game | `launch.bat` or `cargo run` |
| Build game | `build_rust.bat` or `cargo build` |
| Run World Maker | `tools\launch_map_builder.bat` or `cargo run --bin map-builder` |
| Check game | `cargo check` |
| Build Bun CLI | `build.bat` |

## Source map

- `src/main.rs` — app construction, state systems, fullscreen handling.
- `src/types.rs` — shared states, resources, and components.
- `src/constants.rs` — game dimensions, materials, camera values, and UI palette.
- `src/menu.rs` — menu setup and interactions.
- `src/menu_widgets.rs` — reusable Bevy UI builders.
- `src/bindings.rs` — actions, bindings, conflict swaps, and capture.
- `src/equipment.rs` — loadout, Equipment keybind, in-game paper-doll panel.
- `src/game.rs` — lighting, camera, HUD, cursor, and screen-shake.
  [AMENDED 2026-08-15]: camera HDR/bloom/fog and warm ambient; sun light comes from the level.
- `src/player.rs` — player model, weapons, movement, look, and camera behavior.
- `src/combat.rs` — attack/block animation, hit detection, VFX, and dummy death.
- `src/map/` — schema, populate, loading, editor inspect systems.
  [AMENDED 2026-08-15]: `labels.rs` holds World Maker titles/blurbs; inspector copy in `editor.rs`.
  [AMENDED 2026-08-15]: `skelly.rs` is Clippy-style tip copy for the World Maker mascot.
- `tools/map_builder/` — World Maker binary: `main.rs`, `ui.rs`, `tools.rs`, `theme.rs`, `camera.rs`.
  [AMENDED 2026-08-15]: `skelly.rs` + `skelly_model.rs` spawn the corner mascot overlay.
- `src/map/sun.rs` — sun mesh, corona pulse, and play-mode directional light.
- `src/dummy.rs` — shared combat-dummy mesh used by game and builder.
- `src/index.ts` — independent Bun CLI template.

## Known gaps

- No automated tests.
  [AMENDED 2026-08-15]: schema, brush, and seed-file tests now exist under `src/map/`.
  [AMENDED 2026-08-15]: Skelly tip-line tests live in `src/map/skelly.rs` (not run this pass).
- No pause or return-to-menu path after starting gameplay.
- Settings and keybinds are not persisted.
- `src/player.rs` exceeds the project file-size guideline.
- `target/` is not ignored by `.gitignore`.

## Quick links

- [Story and systems (design gate)](STORY_SYSTEMS.md)
- [Source of truth (online links)](SOURCE_OF_TRUTH.md)
- [Map pipeline](MAP_PIPELINE.md)
- [Architecture](ARCHITECTURE.md)
- [Style guide](STYLE_GUIDE.md)
- [Decisions and rationale](My_Thoughts.md)
- [Software bill of materials](SBOM.md)
- [Active work](SCRATCHPAD.md)
- [Changelog](CHANGELOG.md)
- [Detailed workspace README](README.md)
- [Latest audit](debugs/debug_2026-08-15_audit.md)
