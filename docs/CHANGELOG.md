<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Changelog

All notable changes to this project are documented in this file.

## [Unreleased]

### Added

- Skelly: Clippy-style World Maker mascot (mini cute skeleton, corner overlay, speech tips).
  Editor-only; not saved into `.yol`. Click him or **Another tip**; **Hide** tucks him away.
  Cargo was not run this pass.
- World Maker HUD: top/bottom bars, Help (`F1`), place palette, brush shortcuts,
  hover tile readout, paint feedback, and brush preview gizmos.
- `agents.md`: unfinished or placeholder surfaces that could look finished must
  show a visible `[WIP]` badge (code/docs use `// [WIP: …]` / `**WIP**`).
- Yoleck `Sun` placeable: emissive disc, corona, halo rings, flares, and the play-mode key light.
  Seeded in `assets/levels/training_ground.yol`. HDR bloom and sky fog on the game camera.
- Equipment panel (`src/equipment.rs`): default `I`, remappable; gilt in-game slots for
  Head / Chest / Legs / Main Hand / Off Hand; stow/wear starting kit; unequip hides meshes
  and disables attack/block. Cargo was not run this pass.
- `docs/STORY_SYSTEMS.md` — purpose, pillars, systems catalog with SHIPPED/INTENT/OPEN tags, and a design gate so new features are not coded unasked.
- `docs/SOURCE_OF_TRUTH.md` — catalog of official, version-pinned web references.
- Standalone map builder (`map-builder`) and `assets/levels/training_ground.yol`.
- Shared map schema, terrain brush, and Yoleck populate/load pipeline.
- SBOM table of newer available versions with publish dates, plus OSV/RustSec findings for locked crates.
- Root user-facing README and core project summary.
- Architecture, style guide, decision record, and dated audit log.
- Settings screen: Look Sensitivity, Walk Speed, Shadows.
- Run action: default `Shift`, remappable. Press once to run, again to walk.
- Keybinds screen: click a bind, press a key. Conflicts swap. Esc cancels. Look stays mouse.

### Changed

- Map builder UI retitled World Maker: gilt egui theme, informative inspector copy,
  spawn buttons, hold-to-paint, and `[WIP]` on walls/doors.
- Play no longer spawns a hardcoded directional light. The level `Sun` is the key light.
  Game camera uses HDR bloom and atmospheric fog; ambient is warm.
- `OnExit(InGame)` despawns world entities so Play can be repeated.
- Audited lockfiles against crates.io, npm, OSV, and local `rustc`/`bun` versions; annotated SBOM without upgrading packages.
- Audited README and SBOM facts against source, scripts, and lockfiles.
- Documented the current combined Settings/keybind layout and chibi player.
- Recorded audit findings as out of scope without changing game behavior.
- Main menu rebuilt as a battered, stacked gilt frame on soot-black velvet.
- Home now contains only Play, Settings, and Quit; Play is the sole brass-plate action.
- Keybinds moved into the two-column Settings panel beside gameplay options.
- Menu palette now uses dirtier brass, scuffed mahogany, ash, and muted ivory.
- Home menu is Play / Settings / Keybinds / Quit on a dark gilt card.
- Gameplay reads `KeyBindings` instead of hardcoded WASD / click / C / Esc / F12.
- `launch.bat` now starts **The Last Likeness** via `cargo run` (was the Bun CLI).
- Player is a Nintendo-style chibi: tan skin, brown hair clumps, big shiny eyes, stubby limbs.
- Starting outfit is a linen loincloth only (front flap, back flap, crotch wrap, leather cord). Toga removed.

### Removed

- `launch_rust.bat` — duplicate game launcher.
