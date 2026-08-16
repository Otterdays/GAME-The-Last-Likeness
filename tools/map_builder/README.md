# Map Builder

Standalone Bevy editor for The Last Likeness. It writes `.yol` levels into
`assets/levels/` and the game loads those files directly.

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

- Top-down camera: Vpeol orbit/pan (middle mouse / standard Yoleck 3D controls)
- Click to select, drag to move on the ground plane
- Ctrl+LMB: apply the terrain brush
- Yoleck side panel: create Terrain, Floor, Wall, Door, Prop, CombatDummy, PlayerSpawn
- Inspector: size, surface, yaw, and terrain half-size
- Save/open from the Yoleck levels panel

Phase 1 walls and doors are layout markers. They do not block movement yet.
