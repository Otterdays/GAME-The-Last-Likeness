<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Map Pipeline

**Updated:** 2026-08-15

[AMENDED 2026-08-15]: Skelly is the World Maker assistant (Clippy-style mini skeleton).
He lives in a screen-corner overlay (`tools/map_builder/skelly.rs`). Tips are in
`src/map/skelly.rs`. He is not a Yoleck type and must not be written into `.yol` files.

[AMENDED 2026-08-15]: The builder window is titled World Maker. HUD, Help (F1),
place palette, brush shortcuts, hover tile, and gilt egui theme live in
`tools/map_builder/ui.rs`. Walls and doors show `[WIP]` because they do not block yet.

[AMENDED 2026-08-15]: Placeables also include `Sun` (`SunParams` radius + illuminance).
Training ground seeds one in the sky. Game Play uses that sun as the directional key light.

## Roles

- **World Maker** (`cargo run --bin map-builder` or `tools/launch_map_builder.bat`):
  terrain, modular rooms, props, spawn markers, save/load. In-app Help is F1.
- **Blender**: custom meshes, UVs, animation, collision proxies. Export glTF/GLB.
- **Krita or Material Maker**: textures. Not used in Phase 1.
- Do not use Tiled or LDtk for this 3D world.

Official manuals and crate docs for this pipeline are listed in
[SOURCE_OF_TRUTH.md](SOURCE_OF_TRUTH.md) (Bevy 0.14, Yoleck 0.22, Blender, glTF).

## Files

- Levels live in `assets/levels/*.yol` (Yoleck JSON).
- `assets/levels/index.yoli` lists available levels for the editor.
- Shared schema and populate systems live in `src/map/`.
- The game loads `assets/levels/training_ground.yol` on Play. Missing or failed
  loads panic instead of falling back to a hardcoded arena.

## Schema

Version `1` (`TerrainGrid.version`). Empty `cells` arrays expand to a filled
grass grid at load. Placeables are Yoleck entity types: Terrain, Floor, Wall,
Door, Prop, CombatDummy, PlayerSpawn.
[AMENDED 2026-08-15]: `Sun` is also a placeable. It builds an emissive disc, corona, flares,
and (in game mode) the directional key light. Editor keeps its own fill light.
Keep one `Sun` per level (builder treats it as unique, like Terrain and PlayerSpawn).

Combat dummies reuse `src/dummy.rs` and keep `CombatDummy` on the root entity so
existing melee queries still work. Player spawn becomes the playable chibi in
game mode and a cyan capsule in the editor.

## Builder controls

- Select and drag with the Vpeol 3D overlay.
- Inspector sliders edit size, surface, yaw, and terrain half-size.
  [AMENDED 2026-08-15]: Sun radius and illuminance sliders; altitude knob on the sun.
  [AMENDED 2026-08-15]: Inspector shows a type title/blurb, tile counts, paint-all
  surfaces, flatten, yaw snaps, and meters on size sliders.
- Ctrl+LMB applies the Map Tools brush (raise, lower, flatten, paint).
  [AMENDED 2026-08-15]: Hold Ctrl+LMB to repeat. Keys `1`–`4`, `[` `]`, `,` `.`, `G`, `F1`.
  Brush preview gizmos follow the cursor. Snap uses the terrain tile size.
- Optional tile snap on object positions when the left mouse button is up.
- Save from the Yoleck levels panel. That writes the `.yol` file the game reads.
  [AMENDED 2026-08-15]: World Maker palette can spawn the same entity types. Unique
  types (Terrain, PlayerSpawn, Sun) disable once one exists. A hint sits at the top
  of the Level Editor files section.
- Skelly sits in the bottom-right overlay. Click him or **Another tip** for copy.
  **Hide** leaves a **Skelly** chip. Tips follow selection, brush, and whether a
  level is open. F1 help lists him.

## Playtesting

1. Save the level in the builder.
2. Launch `launch.bat` or `cargo run --bin bun-rust-game`.
3. Press Play. Leaving the game despawns `GameEntity` roots and Yoleck level
   entities so a later Play does not duplicate the world.
   [AMENDED 2026-08-15]: Face the dummies (negative Z). The sun sits high in that sky.

## Backups

Copy `assets/levels/` before experimental edits. The builder overwrites the
chosen `.yol` file in place.

## Later phases

- Phase 2: GLB catalog, collision/blocking, gizmos, undo/redo.
- Phase 3: splat materials, chunks, navmesh, probes, streaming.
