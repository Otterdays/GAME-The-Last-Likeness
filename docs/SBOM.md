<!-- PRESERVATION RULE: Never delete or replace content. Append or annotate only. -->
# Software Bill of Materials (SBOM)

**Project:** Bun & Rust Hybrid Workspace (`bun-rust`)  
**Generated On:** August 15, 2026  
**Auditor:** Antigravity  

[AMENDED 2026-08-15]: Added `bevy-yoleck 0.22` (`vpeol_3d`), `serde 1`, and `serde_json 1`
for the map builder. `bevy_egui 0.28` is pulled in by Yoleck. Official docs URLs for
these crates are listed in [SOURCE_OF_TRUTH.md](SOURCE_OF_TRUTH.md).

[AMENDED 2026-08-15]: Dependency audit against crates.io, npm, OSV, and the local toolchains.
No package was added, removed, or upgraded. See the newer-versions and advisory tables below.

## Newer available versions (audited 2026-08-15)

Sources: crates.io, npm registry, rust-lang.org, oven-sh/bun releases. Dates are publish/release dates (UTC).

| Component | In repo | In-repo date | Latest stable | Latest date | Gap |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **bevy** (`Cargo.toml`) | `0.14.0` | 2024-07-04 | `0.19.1` | 2026-08-13 | 5 majors behind |
| **bevy** (`Cargo.lock`) | `0.14.2` | 2024-09-06 | `0.19.1` | 2026-08-13 | 5 majors behind |
| **bun-types** (`bun.lock`) | `1.3.14` | 2026-05-13 | `1.3.14` | 2026-05-13 | current |
| **Bun** runtime (local) | `1.3.14` | 2026-05-13 | `1.3.14` | 2026-05-13 | current |
| **rustc / cargo** (local) | `1.97.1` | 2026-07-16 | `1.97.1` | 2026-07-16 | current |
| **Rust** row in table below | `1.75+` | 2023-12-28 | `1.97.1` | 2026-07-16 | SBOM minimum is stale |

`bun-types@latest` currently resolves to the same version as the installed Bun runtime. A `1.4.0-canary` types package exists (2026-05-19) but is not a stable release. Bevy `0.19.1` MSRV is `1.95.0`; the local compiler already satisfies that, but upgrading Bevy is a breaking API jump, not a patch.

### Bevy versions newer than the lockfile

| Version | Published | Role |
| :--- | :--- | :--- |
| `0.15.0` | 2024-11-29 | First major after locked `0.14.2` |
| `0.15.3` | 2025-02-24 | Last `0.15` patch |
| `0.16.0` | 2025-04-24 | Major |
| `0.16.1` | 2025-05-30 | Last `0.16` patch |
| `0.17.0` | 2025-09-30 | Major |
| `0.17.3` | 2025-11-17 | Last `0.17` patch |
| `0.18.0` | 2026-01-13 | Major |
| `0.18.1` | 2026-03-04 | Last `0.18` patch |
| `0.19.0` | 2026-06-19 | Major |
| `0.19.1` | 2026-08-13 | Current crates.io stable |

### Advisory findings (OSV batch of 438 crates.io lock entries)

`cargo audit` is not installed. Scan used OSV `querybatch` plus direct queries for `bevy@0.14.2` and `bun-types@1.3.14`. No known CVE-class advisories on those direct packages.

| Locked crate | Advisory | Type | Patched version | Advisory date |
| :--- | :--- | :--- | :--- | :--- |
| **event-listener** `5.4.1` (also `2.5.3`, unaffected) | [RUSTSEC-2026-0221](https://rustsec.org/advisories/RUSTSEC-2026-0221) | INFO Unsound (`!Send` tag can cross threads) | `5.4.2` (2026-07-27) | 2026-07-31 |
| **paste** `1.0.15` | [RUSTSEC-2024-0436](https://rustsec.org/advisories/RUSTSEC-2024-0436) | INFO Unmaintained | none (latest is `1.0.15`, 2024-05-07) | 2025-03-07 |
| **ttf-parser** `0.25.1` | [RUSTSEC-2026-0192](https://rustsec.org/advisories/RUSTSEC-2026-0192) | INFO Unmaintained | none (latest is `0.25.1`, 2024-11-29) | 2026-06-29 |

`event-listener 5.4.2` is a patch that may be pullable with `cargo update -p event-listener` without a Bevy upgrade; not applied in this audit. `paste` and `ttf-parser` are Bevy-tree transitives with no newer crate versions.

[AMENDED 2026-08-15]: Added `bevy-yoleck 0.22` (`vpeol_3d`), `bevy_egui 0.28` (via Yoleck),
`serde 1` with derive, and `serde_json 1` for the map builder and level files.
No packages were removed.

[AMENDED 2026-08-15]: Documentation audit only; no package was added, removed, or updated.
`Cargo.toml` requests Bevy `0.14.0`, while `Cargo.lock` resolves Bevy `0.14.2`.
`bun-types` remains locked at `1.3.14` from the `latest` package specification.

[AMENDED 2026-08-15]: Launch scripts consolidated (`launch.bat` = game). No package add/remove.  

[AMENDED 2026-08-15]: Gilded menu + nested keybinds use existing Bevy UI only. No package add/remove.  

## 📦 Core Applications & Toolchains

| Component | Type | Version | License | Release Date | Description |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **bun-rust-game** | Rust Application | `0.1.0` | Proprietary | 2026-08-15 | Main 3D Action Game executable |
| **bun-template-app** | Bun Application | `1.0.0` | Proprietary | 2026-08-15 | Standalone CLI app executable |
| **Rust / Cargo** | Toolchain | `1.75+` | MIT / Apache 2.0 | Dec 2023 | Rust compiler and package manager. [AMENDED 2026-08-15]: local toolchain is `rustc`/`cargo` `1.97.1` (2026-07-16). |
| **Bun** | Toolchain/Runtime| `v1.0+` | MIT | Sep 2023 | JavaScript/TypeScript runtime and compiler. [AMENDED 2026-08-15]: local Bun is `1.3.14` (2026-05-13), which is current stable. |

## 🦀 Rust Dependencies (Direct)

| Component | Type | Version | Origin | Added On | Description |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **bevy** | Rust Crate | `0.14.0` | crates.io | 2026-08-15 | Data-driven game engine used for the game. [AMENDED 2026-08-15]: lockfile is `0.14.2` (2024-09-06); latest crates.io is `0.19.1` (2026-08-13). |
| **bevy-yoleck** | Rust Crate | `0.22.0` | crates.io | 2026-08-15 | Level editor kit with `vpeol_3d` for map-builder and game load |
| **serde** | Rust Crate | `1.0.229` | crates.io | 2026-08-15 | Derive serialization for map schema |
| **serde_json** | Rust Crate | `1.0.150` | crates.io | 2026-08-15 | JSON `.yol` / `.yoli` parsing |

## ⚡ Bun / Node.js Dependencies (Direct)

| Component | Type | Version | Origin | Added On | Description |
| :--- | :--- | :--- | :--- | :--- | :--- |
| **bun-types** | npm Package | `1.3.14` | npmjs.com | 2026-08-15 | TypeScript definitions for Bun API (`devDependencies`). [AMENDED 2026-08-15]: still current stable (`1.3.14`, 2026-05-13). |

---

> **Audit Note:** A manual check of the lockfiles (`Cargo.lock` and `bun.lock`) indicates no immediate discrepancies in version pinning. Transitive dependencies for `bevy` are fully locked and resolved. The `bun-types` version has resolved to `1.3.14` from the `latest` specifier in `package.json`.
>
> [AMENDED 2026-08-15]: OSV found no CVE-class hits on `bevy@0.14.2` or `bun-types@1.3.14`. Transitive INFO advisories: `event-listener 5.4.1` (unsound, patched in `5.4.2`), plus unmaintained `paste` and `ttf-parser`. Bevy is five majors behind current crates.io. No packages were changed.
