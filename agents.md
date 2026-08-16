# Agent Behavior Guidelines

## Skill Priority Order

Always use `/caveman` skill first thing when starting any task. This ensures consistent approach to all agent work.

### Workspace availability — 2026-08-15

`/caveman` is not installed in this workspace. Continue checking for it first on every task.
While it remains unavailable, read `docs/SUMMARY.md`, `docs/SBOM.md`, `docs/SCRATCHPAD.md`,
`docs/STYLE_GUIDE.md`, and `docs/SOURCE_OF_TRUTH.md` before selecting another applicable skill.

If `/caveman` is not available or relevant, fall back to other skills in the following order:

1. `/caveman` - Primary skill, use first
2. `customize-opencode` - Secondary skill for opencode configuration
3. Any other applicable skills based on task context

## Task Initiation

When beginning any new task or project:
1. Check for `/caveman` skill applicability
2. If applicable, invoke `/caveman` before proceeding with other work
3. Document the outcome of `/caveman` usage
4. Read `docs/SUMMARY.md` then `docs/SOURCE_OF_TRUTH.md` for official URLs
5. For any player-facing feature, content type, or fantasy change, read
   `docs/STORY_SYSTEMS.md` and follow its design gate (ask unless SHIPPED or
   explicitly requested). Do not invent systems, lore names, or jobs into code.
6. Proceed with remaining task steps
7. Before leaving any stub, placeholder, or half-wired surface, apply the WIP badge
   rule below. A silent fake is a bug.

## Design gate

`docs/STORY_SYSTEMS.md` is the purpose / systems bible. Tags:

- SHIPPED — may fix or harden
- INTENT / PROPOSED / OPEN — describe and ask; do not implement
- APPROVED still needs an explicit "build this" from the user
- REJECTED — do not revive unless the user brings it back

After a user decision, amend that file. Do not delete old intent.

## Incomplete / placeholder surfaces (WIP)

If a player, map-builder user, or later agent could mistake unfinished work for a
working feature, mark it **WIP** where they will see it. Comments alone are not
enough for anything on screen.

**Must badge** (visible `[WIP]` on the label the human reads):

- Buttons, menu rows, HUD text, inspector titles, palette entries that do not do
  the thing they imply
- Settings that do not apply, or apply but do not persist, if the UI still looks live
- Empty or fake inventory, equipment, lists, stats, or world props that look real
- Interactables, doors, walls, or gizmos that look complete but are collision/logic stubs
- Docs or UI copy that describe a feature as present when it is not shipped

**Must badge** (code / docs when the surface is not player-visible):

- `// [WIP: <what is fake and what is left>]` on the stub
- `**WIP**` on the doc heading
- Keep the literal token `WIP` (uppercase) so it is greppable

**Do not:**

- Ship a silent stub that looks finished
- Leave placeholder art, UI, or data unmarked "because it is temporary"
- Tag a system **SHIPPED** in `docs/STORY_SYSTEMS.md` while it still has WIP marks
- Hide incompleteness only in SCRATCHPAD

**When removing WIP:**

- Strip the badge only after the thing works end-to-end for the player or builder
- Grep the repo for `WIP` before claiming a slice is done

## Online lookup flow

Use `docs/SOURCE_OF_TRUTH.md` as the catalog of official links (Bevy 0.14, Yoleck 0.22,
crates.io, docs.rs, Bun, RustSec/OSV, Blender/glTF).

1. Find the URL in `docs/SOURCE_OF_TRUTH.md` before a web search
2. Prefer the version-pinned docs.rs / GitHub tag that matches `Cargo.lock` or `bun.lock`
3. If a new crate or tool is adopted, append its official docs URL to that file in the
   same change as `docs/SBOM.md`
4. If a URL moves, annotate with `[AMENDED YYYY-MM-DD]:`; do not delete the old entry

## Documentation Keeping

- Keep `agents.md` updated with any changes to skill availability or preferences
- Ensure `/caveman` reference reflects the current best practice
- Keep `docs/SOURCE_OF_TRUTH.md` current whenever lookup sources change
- Update this file whenever skill priorities change or new skills are added
- Keep the WIP badge rule in this file; do not weaken it to "comment only"