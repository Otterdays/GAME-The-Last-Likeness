<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Map Pipeline

**Updated:** 2026-08-15

## Roles

- **Map Builder** (`cargo run --bin map-builder` or `tools/launch_map_builder.bat`):
  terrain, modular rooms, props, spawn markers, save/load.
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

Combat dummies reuse `src/dummy.rs` and keep `CombatDummy` on the root entity so
existing melee queries still work. Player spawn becomes the playable chibi in
game mode and a cyan capsule in the editor.

## Builder controls

- Select and drag with the Vpeol 3D overlay.
- Inspector sliders edit size, surface, yaw, and terrain half-size.
- Ctrl+LMB applies the Map Tools brush (raise, lower, flatten, paint).
- Optional tile snap on object positions when the left mouse button is up.
- Save from the Yoleck levels panel. That writes the `.yol` file the game reads.

## Playtesting

1. Save the level in the builder.
2. Launch `launch.bat` or `cargo run --bin bun-rust-game`.
3. Press Play. Leaving the game despawns `GameEntity` roots and Yoleck level
   entities so a later Play does not duplicate the world.

## Backups

Copy `assets/levels/` before experimental edits. The builder overwrites the
chosen `.yol` file in place.

## Later phases

- Phase 2: GLB catalog, collision/blocking, gizmos, undo/redo.
- Phase 3: splat materials, chunks, navmesh, probes, streaming.
