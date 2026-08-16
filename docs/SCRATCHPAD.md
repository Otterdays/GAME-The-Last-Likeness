<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# SCRATCHPAD

**Updated:** 2026-08-15

## Active — Skelly (World Maker mascot)

- `/caveman` still unavailable; used project docs then built Skelly after an explicit ask.
- Clippy-style editor helper: mini cute skeleton, overlay camera (render layer 1), speech balloon.
- Editor-only. Not a Yoleck placeable. Not saved into `.yol`. Not in Play.
- Cargo was not run on this finish-up pass (user request).

## Last 5 actions — Skelly

1. Tip resolver + tests in `src/map/skelly.rs` (greeting, no-level, selection, brush, idle).
2. Procedural chibi skeleton in `tools/map_builder/skelly_model.rs` (big skull, glow eyes, bandana, wave arm).
3. Overlay viewport, look-at-cursor, poke/hide, idle bob/wave/talk in `tools/map_builder/skelly.rs`.
4. Wired into `map-builder` startup/update. F1 help mentions clicking Skelly.
5. Annotated MAP_PIPELINE, CHANGELOG, SUMMARY, ARCHITECTURE, World Maker README. Did not run cargo.

## Next

- Manual smoke: launch World Maker, open `training_ground.yol`, watch Skelly greet, select a wall, click him for another tip, Hide then reopen.
- Optional later: `cargo fmt` / `cargo test --lib map::skelly` / `cargo check --bin map-builder`.

## Out-of-Scope Observations — Skelly

- Do not spawn Skelly in the game binary. He is World Maker chrome, not a level entity.

## Active — World Maker UI

- `/caveman` still unavailable; used project docs (no cargo this finish pass).
- Map builder chrome is World Maker: gilt theme, HUD bars, F1 help, place palette,
  brush shortcuts, hover tile, paint feedback, gizmo preview, inspector blurbs.
- Walls/doors palette titles show `[WIP]` (layout only, no collision yet).
- Did not run `cargo check` / `cargo fmt` (user asked not to).

## Last 5 actions — World Maker UI

1. Added `src/map/labels.rs` plus brush/surface display helpers.
2. Rebuilt `tools/map_builder` UI (`theme.rs`, `ui.rs`, tools/shortcuts/gizmos).
3. Inspector: type blurb, terrain fill, yaw snaps, sun copy.
4. `[WIP]` on Wall/Door placeable titles.
5. Annotated MAP_PIPELINE, CHANGELOG, SUMMARY, ARCHITECTURE, READMEs, launch bat.

## Next

- Manual smoke: open World Maker, load `training_ground.yol`, paint, place, Save, Play.
- Optional: `cargo fmt` + `cargo check --bin map-builder` when ready.

## Active — equipment menu

- `/caveman` still unavailable; used project docs then built equipment after an explicit ask.
- No equipment keybind or menu existed. Added `InputAction::Equipment` (default `I`) and
  `src/equipment.rs` paper-doll + stow list for the starting kit.
- Cargo was not run on this finish-up pass (user request).

## Last 5 actions — equipment

1. Confirmed bindings had no Equipment action and no in-game gear UI.
2. Added remappable Equipment bind, Loadout, gilt panel, wear/stow, mesh hide.
3. Attack requires sword; block requires shield. Cursor stays free while the panel is open.
4. Amended STORY_SYSTEMS (SHIPPED starting-kit menu; loot still gated), SUMMARY, CHANGELOG.
5. Did not add loot, extra items, or a general inventory. Did not run cargo.

## Next

- User smoke: Play, press `I`, stow sword/shield/loincloth, wear from Stowed, rebind in Settings.
- Optional later: local `cargo check` / `cargo test equipment --lib`.

## Out-of-Scope Observations — equipment pass

- Head and Chest slots are empty on purpose. Do not fill them with placeholder armor.
- Stow list is not a loot bag.

## Completed — sun placeable

- Shipped. User asked to skip cargo; no `cargo check` / `cargo test` this wrap-up.
- Training ground has one `Sun` at `(28, 48, -44)` with radius `5.5` and illuminance `22000`.
- Play: sun is the directional key light. Camera is HDR + bloom + sky fog. Warm ambient.
- Builder: unique placeable, altitude knob, radius/illuminance sliders. Editor keeps its own fill light.

## Last 5 actions — sun wrap-up

1. Left runtime code as-is (`src/map/sun.rs`, schema, populate, seed `.yol`).
2. Annotated ARCHITECTURE, README, My_Thoughts, MAP_PIPELINE, SUMMARY, CHANGELOG.
3. Marked this scratchpad section complete. Did not run cargo.
4. `/caveman` still unavailable.
5. Did not touch equipment, skelly mascot, or other in-flight work.

## Next

- Manual Play: look toward the dummies; sun should sit in the sky with bloom.
- Optional later: `cargo fmt` / `cargo check` when you want a compile pass.

## Active — WIP badge rule in agents.md

- `/caveman` still unavailable; used project docs then updated `agents.md`.
- Rule: unfinished / placeholder / non-functional surfaces that could look finished
  must show a visible `[WIP]` badge (or `// [WIP: …]` / `**WIP**` when not on screen).
- Did not badge existing stubs in game/builder code this pass.

## Last 5 actions — WIP badge rule

1. Confirmed `/caveman` is not in this workspace.
2. Read SUMMARY, SBOM, SCRATCHPAD, STYLE_GUIDE, SOURCE_OF_TRUTH, STORY_SYSTEMS, agents.md.
3. Added Task Initiation step 7 plus an Incomplete / placeholder surfaces section.
4. Annotated CHANGELOG; left STYLE_GUIDE comment prefixes as-is (content doc).
5. No runtime code changes.

## Next

- Next time a stub is touched, apply `[WIP]` on the visible label.
- Optional later: add WIP to STYLE_GUIDE comment prefixes if the user wants it there too.

## Out-of-Scope Observations — WIP pass

- Walls/doors still do not block movement and are not WIP-badged in the builder yet.
- STYLE_GUIDE still lists only `TODO:` / `FIXME:` / `NOTE:`.

## Active — sun placeable

- `/caveman` still unavailable; used project docs + Bevy 0.14 bloom/fog/light APIs.
- Added Yoleck `Sun` (`SunParams`) with emissive disc, corona, rings, flares.
- Seeded in `training_ground.yol` at `(28, 48, -44)`. Play uses it as the key light.
- Game camera: HDR, TonyMcMapface, threshold bloom, atmospheric fog. Warm ambient.

[AMENDED 2026-08-15]: Wrapped up. Cargo skipped on request. See Completed — sun placeable.

## Last 5 actions — sun

1. Registered `Sun` entity type, editor sliders, and altitude knob.
2. Built procedural sun mesh + directional light in `src/map/sun.rs`.
3. Dropped a sun into `assets/levels/training_ground.yol`.
4. Removed hardcoded play-mode directional light from `game.rs`.
5. Docs: SCRATCHPAD, CHANGELOG, SUMMARY, MAP_PIPELINE.

## Next

- Launch Play and look toward the dummies; sun should sit in the sky with bloom.
- Optional: raise/lower via the editor altitude knob, then save.

[AMENDED 2026-08-15]: Next is a manual Play look, not more code.

## Active — story / systems bible

- `/caveman` still unavailable; used project docs then wrote `docs/STORY_SYSTEMS.md`.
- North star captured: pirate-era survival + adventure tone + RPG + GW1 towns/henchmen/jobs +
  boat ownership ladder. Everything except the training-arena slice is INTENT/OPEN/PROPOSED.
- Design gate: agents ask before adding player-facing systems.

## Last 5 actions — story / systems

1. Read SUMMARY, SBOM, SCRATCHPAD, STYLE_GUIDE, SOURCE_OF_TRUTH, My_Thoughts, ARCHITECTURE, README.
2. Confirmed no existing story bible; current build is a gilt melee training yard.
3. Wrote `docs/STORY_SYSTEMS.md` with tags, pillars, catalog, and open questions.
4. Pointed `agents.md`, SUMMARY, SOURCE_OF_TRUTH, My_Thoughts, CHANGELOG at the gate.
5. Did not implement any new gameplay systems.

## Next

- User answers the open questions in STORY_SYSTEMS.md (title, supernatural, jobs vs ship roles,
  first content slice, firearms, single-player).
- Do not start ships/towns/survival code until a slice is named.

## Out-of-Scope Observations — story pass

- Existing Victorian-gilt UI vs Caribbean wood-and-canvas is unresolved on purpose.
- "The Last Likeness" has no locked lore meaning yet.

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
