# World Maker

Standalone Bevy editor for The Last Likeness (`map-builder`). It writes `.yol`
levels into `assets/levels/` and the game loads those files directly.

The window title is **World Maker**. In-app Help is **F1**.

## Run

From the repo root:

```batch
tools\launch_map_builder.bat
```

or:

```powershell
cargo run --bin map-builder
```

## Controls

- Top bar: current brush, hovered tile, selection, Help
- Bottom bar: snap, object counts, last paint result
- Right **World Maker** panel: terrain brush, place palette, snap
- **Level Editor** (Yoleck): open/save `.yol` files, inspector
- Camera: right-drag pan, middle-drag orbit, scroll zoom
- Click to select, drag to move on the ground plane
- Ctrl+LMB (hold to repeat): terrain brush
- Keys: `1`–`4` brush modes, `[` `]` radius, `,` `.` strength, `G` snap, `F1` help
- Palette: Terrain, Floor, Wall [WIP], Door [WIP], Prop, CombatDummy, PlayerSpawn, Sun
- Inspector: size, surface, yaw snaps, terrain fill, sun radius/illuminance
- Save/open from the Level Editor files section
- **Skelly** (bottom-right): cute mini skeleton with Clippy tips. Click him or
  **Another tip**. **Hide** tucks him; a **Skelly** chip brings him back.
  He is editor chrome only and is not saved into the level.

Phase 1 walls and doors are layout markers. They do not block movement yet.
