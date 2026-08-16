<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Source of Truth — Online References

**Updated:** 2026-08-15

Canonical catalog of URLs this project uses to look up APIs, versions, security, and tools.
Prefer these over ad-hoc search. When a new stack or crate is adopted, append a row here
in the same pass as the SBOM update.

Pinned versions in this repo: Bevy `0.14.x` (lock `0.14.2`), Bevy-Yoleck `0.22`, Bun `1.3.14`.
Always match docs to the **installed** version, not latest.

## Agent lookup flow

1. Read this file for the official URL.
2. Open the version-pinned page when one exists (Yoleck `0.22`, Bevy `0.14`).
3. Confirm the API against the crate actually in `Cargo.lock` / `bun.lock`.
4. If a link is dead or a version moved, add an `[AMENDED YYYY-MM-DD]:` note. Do not delete the old URL.

## Engine and editor

| Need | URL |
| --- | --- |
| Bevy book | https://bevyengine.org/learn/book/introduction/ |
| Bevy 0.14 API | https://docs.rs/bevy/0.14.2/bevy/ |
| Bevy 0.14 crate | https://docs.rs/crate/bevy/0.14.2 |
| Bevy GitHub | https://github.com/bevyengine/bevy |
| Bevy-Yoleck 0.22 API | https://docs.rs/bevy-yoleck/0.22.0/bevy_yoleck/ |
| Bevy-Yoleck 0.22 crate | https://docs.rs/crate/bevy-yoleck/0.22.0 |
| Bevy-Yoleck repo (v0.22.0 tag) | https://github.com/idanarye/bevy-yoleck/tree/v0.22.0 |
| Bevy-Yoleck crates.io | https://crates.io/crates/bevy-yoleck |
| bevy_egui 0.28 API | https://docs.rs/bevy_egui/0.28.0/bevy_egui/ |
| egui 0.28 API | https://docs.rs/egui/0.28.1/egui/ |

## Rust and crates

| Need | URL |
| --- | --- |
| rustup install | https://rustup.rs/ |
| Rust language book | https://doc.rust-lang.org/book/ |
| Cargo book | https://doc.rust-lang.org/cargo/ |
| crates.io | https://crates.io/ |
| docs.rs | https://docs.rs/ |
| serde 1 API | https://docs.rs/serde/1.0.229/serde/ |
| serde_json 1 API | https://docs.rs/serde_json/1.0.150/serde_json/ |
| Edition 2021 guide | https://doc.rust-lang.org/edition-guide/rust-2021/index.html |

## Bun and TypeScript

| Need | URL |
| --- | --- |
| Bun install (Windows) | https://bun.sh/install |
| Bun docs | https://bun.com/docs |
| Bun GitHub | https://github.com/oven-sh/bun |
| bun-types on npm | https://www.npmjs.com/package/bun-types |
| TypeScript handbook | https://www.typescriptlang.org/docs/handbook/intro.html |

## Security and version audits

| Need | URL |
| --- | --- |
| OSV | https://osv.dev/ |
| RustSec advisories | https://rustsec.org/advisories/ |
| crates.io Bevy versions | https://crates.io/crates/bevy/versions |
| crates.io rustc releases | https://blog.rust-lang.org/releases/ |
| Bun releases | https://github.com/oven-sh/bun/releases |
| RUSTSEC-2026-0221 (event-listener) | https://rustsec.org/advisories/RUSTSEC-2026-0221 |
| RUSTSEC-2024-0436 (paste) | https://rustsec.org/advisories/RUSTSEC-2024-0436 |
| RUSTSEC-2026-0192 (ttf-parser) | https://rustsec.org/advisories/RUSTSEC-2026-0192 |

## World-building tools (Phase 2+)

| Need | URL |
| --- | --- |
| Blender manual | https://docs.blender.org/manual/en/latest/ |
| glTF 2.0 spec | https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html |
| Krita docs | https://docs.krita.org/en/ |
| Material Maker | https://www.materialmaker.org/ |
| TrenchBroom (later, brush interiors only) | https://trenchbroom.github.io/ |

## Project docs (local)

Do not treat these as internet sources. They are the in-repo start path:

- `docs/SUMMARY.md` — status and file map
- `docs/SBOM.md` — locked dependency versions
- `docs/SCRATCHPAD.md` — active work
- `docs/STYLE_GUIDE.md` — conventions
- `docs/STORY_SYSTEMS.md` — purpose, fantasy, systems tags, design gate
- `docs/MAP_PIPELINE.md` — level files and builder
- `docs/ARCHITECTURE.md` — runtime shape
- `agents.md` — agent skill order and this lookup flow
