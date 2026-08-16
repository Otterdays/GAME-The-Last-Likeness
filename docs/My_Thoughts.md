<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Decisions and Rationale

**Updated:** 2026-08-15

## Equipment paper-doll (user-asked)

The Equipment action and in-game panel exist because the user asked to build them.
Scope is the starting kit only (loincloth, training sword, training shield), plus empty
Head and Chest slots. Stow/wear updates the chibi. This is not a loot inventory.

## Sun is a level entity

The training-ground key light is a Yoleck `Sun`, not a hardcoded `DirectionalLight` in
`setup_game`. That keeps sky position, disc size, and brightness in the `.yol` file so the
builder can move it. Play aims the directional light at world origin. The editor keeps a
separate fill light so maps without a sun are still visible.

## Design-gated story and systems

The north star is an age-of-sail mix: survival, pirate-adventure tone, RPG growth, Guild Wars 1
town hubs with hireable henchmen, Guild Wars-style jobs/professions, and a boat-ownership ladder.

That is **intent**, not a backlog. `docs/STORY_SYSTEMS.md` is the gate. Agents must not add
player-facing systems (ships, hunger, towns, NPCs, jobs, guns, magic, multiplayer) unless the
user explicitly asks to build that slice. Open questions stay unanswered rather than filled in
by the agent.

The current gilt training-arena slice stays the playable prototype until a next slice is chosen.

## Map builder as a separate binary

The editor is a second Bevy app so gameplay input (cursor lock, combat) does not fight
level editing. Bevy-Yoleck 0.22 matches Bevy 0.14 and writes the same `.yol` files the
game loads. Terrain is one serializable grid entity; props are individual Yoleck types.

Phase 1 walls and doors are layout only. Collision waits until a physics/blocking pass.

## Procedural chibi player

The player uses Bevy primitives so proportions, colors, weapon placement, and camera framing can be
iterated without an external modeling pipeline. The large head, readable eyes, short limbs, and
simple loincloth establish a recognizable silhouette at prototype scale.

Trade-off: `player.rs` has grown beyond the project file guideline. Splitting model construction
from movement/camera behavior is a future cleanup, not part of the documentation pass.

## Minimal starting outfit

The linen loincloth replaces the earlier armor-heavy design. This makes the body silhouette and
animation readable and gives future equipment a clear visual progression.

## Settings and keybinds share one screen

The current menu keeps Home focused on Play, Settings, and Quit. Options and controls fit into one
two-column Settings panel, reducing navigation depth for a small prototype.

Trade-off: the settings panel may need tabs or separate states if more options are added.

## Session-only configuration

Settings and keybinds are Bevy resources with defaults. They are not saved to disk. This keeps the
prototype simple while the available settings are still changing.

Persistence should be introduced when settings stabilize and startup error handling is designed.

## Dormant Bun CLI

The repository began as a Bun/Rust hybrid workspace. The Bun CLI still builds independently, but it
does not support the game. It remains documented to avoid implying that `package.json`,
`src/index.ts`, or `build.bat` participate in the Rust runtime.

Long term, either give the CLI a game-related purpose or remove it in an explicitly scoped cleanup.

## State flow

The current flow is intentionally one-way into gameplay. There is no pause or return-to-menu state.
That is acceptable for a training-arena slice but should be addressed before adding longer sessions
or persistent settings.
