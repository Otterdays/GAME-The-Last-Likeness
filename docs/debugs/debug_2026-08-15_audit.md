<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Project Audit — 2026-08-15

## Scope

Read-only audit of project documentation, Rust/TypeScript entry points, launch scripts,
dependencies, and repository hygiene. Runtime code was not changed.

## Documentation drift

### Menu structure

`docs/README.md` described separate Settings and Keybinds screens. Current code has only
`MainMenu`, `Settings`, and `InGame` states. Home contains Play, Settings, and Quit. Gameplay
options and keybinds share the Settings panel.

Resolution: documentation annotated; no code change.

### Player presentation

The detailed README described an older armored warrior. Current `player.rs` and `constants.rs`
construct a chibi fighter with tan skin, brown hair, large eyes, a linen loincloth, sword, and
shield.

Resolution: documentation annotated; historical text retained under the preservation rule.

### Launch paths

The old project tree listed the deleted `launch_rust.bat` and described `launch.bat` as the Bun CLI
launcher. Current `launch.bat` runs `cargo run`; `build.bat` independently compiles the Bun CLI.

Resolution: documentation annotated.

### Dependency versions

`Cargo.toml` specifies `bevy = "0.14.0"`, which permits compatible patch releases. `Cargo.lock`
resolves Bevy `0.14.2`. The SBOM previously listed only `0.14.0`.

Resolution: SBOM annotated. No dependency change was made.

## Code and repository findings

### Unused map stub

`src/map.rs` defines `WorldSettings` and `Map`, but `main.rs` does not declare `mod map`.
Checkerboard terrain setup is implemented directly in `game.rs`.

Recommended follow-up: either remove the stub or move terrain ownership into a declared map module.

### File and function size

`src/player.rs` is 837 lines, exceeding the 400-line project guideline. Procedural model helpers
also create large construction sections.

Recommended follow-up: split procedural model construction, weapons, and movement/camera systems
into focused modules without changing behavior.

### Generated Rust output

`.gitignore` excludes `node_modules` and `dist` but not Cargo's `target/`.

Recommended follow-up: add `target/` in a repository-hygiene change.

### Verification coverage

No automated tests were found. Input conflict swapping, damage rules, and state transitions are
good candidates for pure unit tests.

Recommended follow-up: extract small testable rules before adding broad integration tests.

### Gameplay lifecycle

After entering `InGame`, there is no pause or return-to-menu transition. Settings and bindings are
session-only.

Recommended follow-up: design pause/exit behavior before persistent configuration.

### Cursor re-lock binding

`game::handle_cursor_grab` re-locks the cursor on left mouse button regardless of the configured
Attack binding. Unlock uses the binding resource.

Recommended follow-up: decide whether re-lock should follow Attack or remain a fixed UX gesture,
then document and implement that decision.

## Validation target

- All new `docs/` files contain the preservation header.
- Markdown links point to existing project files.
- `cargo fmt --check` and `cargo check` should remain unaffected because this pass changes docs only.
