<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Style Guide

**Updated:** 2026-08-15

## Priorities

1. Ship a clear, responsive player experience.
2. Prefer simple code over clever abstractions.
3. Add abstractions after a pattern repeats three times.
4. Fail fast at boundaries and keep errors visible.

## Rust

- Use `snake_case` for functions, variables, and modules.
- Use `PascalCase` for types, components, resources, and states.
- Prefer typed resources/components and `Result` over comments or panics.
- Handle fallible single-entity queries with `let Ok(...) = ... else { return; };`.
- Keep systems focused. Target 50 lines per function and 400 lines per file.
- Keep lines at or below 100 characters where practical.
- Put shared tuning values in `constants.rs`; avoid unexplained values in systems.
- Separate entity construction from per-frame behavior when practical.

## TypeScript

- Use `camelCase` for values/functions and `PascalCase` for types.
- Use strict types and `async`/`await` at asynchronous boundaries.
- Catch or propagate I/O failures; never silently swallow them.

## Comments and traceability

- Explain why, not what.
- Use `TODO:`, `FIXME:`, and `NOTE:` prefixes.
- Link implementation to relevant documentation with:

```rust
// [TRACE: ARCHITECTURE.md]
```

- Do not leave commented-out code or debug logging in shipped paths.

## Documentation

- Every file under `docs/` starts with:

```html
<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
```

- Do not delete historical records. Add newer sections at the top of status docs.
- Correct stale content with `[AMENDED YYYY-MM-DD]:` notes.
- Update `SCRATCHPAD.md`, `CHANGELOG.md`, and `SBOM.md` during relevant work.
- Look up APIs from `docs/SOURCE_OF_TRUTH.md` (version-pinned URLs) before a general web search.
- When adding a crate or tool, append its official docs URL there in the same pass as SBOM.
- Content docs such as this guide and `ARCHITECTURE.md` change only when explicitly requested.

## Files, paths, and secrets

- Use forward slashes in code and quote Windows paths containing spaces.
- Never hardcode credentials, API keys, machine-specific URLs, or ports.
- Keep environment-specific values in ignored environment/config files.
- Do not edit generated output under `target/`, `dist/`, or `node_modules/`.

## Verification

- Run `cargo fmt --check` and `cargo check` after Rust changes.
- Run relevant Bun/TypeScript checks after TypeScript changes.
- Add unit tests around business rules before relying on broad end-to-end coverage.
