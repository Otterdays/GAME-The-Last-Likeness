<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# SCRATCHPAD

**Updated:** 2026-08-15

## Active — git remote

- Repo initialized on `main` (`525eef8`) and pushed to
  https://github.com/Otterdays/The-Last-Likeness
- `origin` tracks `origin/main`. `target/` and `node_modules` stay gitignored.

## Active — source of truth links

- Added `docs/SOURCE_OF_TRUTH.md` with pinned Bevy 0.14, Yoleck 0.22, crates, Bun, and audit URLs.
- `agents.md` now requires that file in the startup and online-lookup flow.

## Last 5 actions — source of truth

1. Collected official URLs used for engine, editor, crates, Bun, and security audits.
2. Wrote `docs/SOURCE_OF_TRUTH.md` with preservation header.
3. Pointed `agents.md` at the lookup flow.
4. Linked it from SUMMARY, STYLE_GUIDE, MAP_PIPELINE, and CHANGELOG.
5. `/caveman` still unavailable; used project docs.

## Next

- Use SOURCE_OF_TRUTH.md on the next API lookup; append new URLs when deps change.

## Active — map builder Phase 1

- Shared `src/map/` schema + Yoleck populate/load.
- Standalone `map-builder` writes `assets/levels/*.yol`.
- Game Play loads `training_ground.yol`; missing files panic.
- `/caveman` still unavailable; used project docs.

## Last 5 actions — map builder

1. Added `bevy-yoleck 0.22`, serde, and a lib/bin split.
2. Extracted dummy spawn and replaced hardcoded arena spawn.
3. Seeded training_ground.yol with original dummy positions.
4. Built tools/map_builder with terrain brush and palette types.
5. Added MAP_PIPELINE.md and tests for schema/brush/seed file.

## Next

- Manual smoke: edit terrain, place a wall, save, Play in game.
- Phase 2: GLB catalog and collision.

## Out-of-Scope Observations — map builder

- Walls/doors do not block movement yet.
- `.gitignore` still does not ignore `target/`.

- SBOM audited. Added newer-versions table with dates. No package upgrades.
- `/caveman` still unavailable; used project docs.

## Active — SBOM / dep audit

- Direct deps unchanged: Bevy `0.14.0` (lock `0.14.2`), `bun-types@1.3.14`.
- Latest Bevy on crates.io is `0.19.1` (2026-08-13). Bun/bun-types/`rustc 1.97.1` are current.
- OSV: no CVE on Bevy 0.14.2 or bun-types. Transitive INFO: `event-listener 5.4.1` unsound (fix `5.4.2`), `paste` and `ttf-parser` unmaintained.

## Last 5 actions — SBOM audit

1. Compared `Cargo.toml` / `Cargo.lock` / `package.json` / `bun.lock` with crates.io and npm.
2. Confirmed local `rustc 1.97.1` and `bun 1.3.14`.
3. OSV-scanned 438 locked crates.io packages.
4. Appended newer-versions + advisory tables to `docs/SBOM.md`.
5. Annotated CHANGELOG and this scratchpad. Did not bump any deps.

## Next

- Optional: `cargo update -p event-listener` to `5.4.2` if the 0.14 tree allows it.
- Bevy 0.14 → 0.19 remains a separate migration.

- Walk Speed setting removed. Run is now a remappable Shift toggle in-game.

- Walk Speed setting removed; run is a remappable Shift toggle.

## Completed — documentation audit and fill-in

- Added root `README.md`, `SUMMARY.md`, `ARCHITECTURE.md`, `STYLE_GUIDE.md`,
  `My_Thoughts.md`, and `debugs/debug_2026-08-15_audit.md`.
- Annotated existing docs without deleting historical content.
- Verified all project docs retain the preservation header.
- `cargo fmt --check` and `cargo check` passed; documentation lint reported no errors.

## Next

- Review the out-of-scope audit findings and select a separate code cleanup task when ready.

## Active — documentation audit and fill-in

- Audited the Rust game, dormant Bun CLI, launch scripts, dependencies, and project docs.
- Added the missing core documentation set and a user-facing root README.
- `/caveman` was checked first but is not available in this workspace; project docs were used
  as the fallback source of truth.

## Last 5 actions — documentation audit

1. Compared `docs/README.md` and `docs/SBOM.md` with source and lockfiles.
2. Confirmed the current menu, settings/keybind, chibi player, and launch behavior.
3. Identified missing core docs and root README.
4. Logged code findings without changing runtime behavior.
5. Prepared architecture, style, decisions, summary, and audit documentation.

## Next — documentation audit

- Verify links and preservation headers across all new docs.
- Run non-mutating Rust and TypeScript checks.

## Out-of-Scope Observations — 2026-08-15 audit

- `src/map.rs` is an unused stub; terrain creation currently lives in `src/game.rs`.
- `src/player.rs` is 837 lines and exceeds the project 400-line guideline.
- `.gitignore` does not ignore Rust's `target/` directory.
- The project has no automated tests.
- The game has no pause or return-to-menu flow after entering `InGame`.
- Cursor re-lock is hardcoded to left mouse button rather than the configured Attack binding.

## Update — gilded menu rethink

- Home reduced to Play / Settings / Quit.
- Keybinds nested into the two-column Settings panel.
- Added stacked worn-gilt frames, chipped corner marks, soot velvet, and tarnished-brass controls.
- Split reusable UI builders into `src/menu_widgets.rs`; menu files stay below 400 lines.
- `cargo check` passed.
- `/caveman` remains active for concise task communication.

## Active

- Chibi Nintendo-style player: tan skin, brown hair, loincloth only (front + back + crotch wrap).
- `/caveman` skill not available in this workspace; proceeded with project docs + existing player pipeline.

## Blockers

- None.

## Last 5 actions

1. Rebuilt player primitive model as a big-head chibi (eyes, hair clumps, stubby limbs).
2. Replaced toga with linen loincloth + leather cord + gold clasp.
3. Third-person camera offset over the shoulder so the face reads.
4. Hands snapped to sword/shield pivots.
5. `cargo check` running.

## Next

- Launch the game and inspect the chibi from third person (front, back, walk).

## Out-of-Scope Observations

- `build.bat` still compiles the Bun CLI; `build_rust.bat` still compiles the game. Two build wrappers remain.
- Bun `src/index.ts` is still a hello-world template unused by the game.

---

## Prior (2026-08-15) — menu / keybinds

### Active

- Split menu into Home / Settings / Keybinds. Premium dark velvet home.
- Rebindable keys wired into movement, combat, camera, cursor, fullscreen.

### Last 5 actions

1. Fixed B0003: cleanup only despawns menu roots, not already-dead children.
2. Built Home / Settings / Keybinds screens; wired remaps into gameplay.
3. Dark gilt card home (Play, Settings, Keybinds, Quit).
4. `cargo check` passed.
5. Annotated README + changelog.

---

## Prior (2026-08-15) — launch bat consolidation

### Active

- Single game launcher: `launch.bat` → `cargo run` (The Last Likeness).
- `launch_rust.bat` deleted.

### Last 5 actions

1. Rewrote `launch.bat` to start the Bevy game.
2. Deleted `launch_rust.bat`.
3. Annotated `docs/README.md` launch + tree sections.
4. Annotated `docs/SBOM.md` (no package change).
5. Added this scratchpad + changelog.
