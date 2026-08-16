<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Changelog

All notable changes to this project are documented in this file.

## [Unreleased]

### Added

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

- Game Play loads the Yoleck level instead of hardcoded terrain and dummy positions.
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
