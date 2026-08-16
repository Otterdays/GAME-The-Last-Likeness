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
5. Proceed with remaining task steps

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