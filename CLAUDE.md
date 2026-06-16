# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Instructions

- Répondre en français.
- Commentaires au-dessus du code (jamais inline).
- Code, commentaires et descriptions de tests en anglais.
- Named arguments sur les appels complexes.
- Après chaque modification, toujours lancer : `mise dev:check`.

## What this is

A Rust/WASM Zed extension that launches `mcp-grimoire-server` as a context server.
Auto-detects `.mcp-grimoire.yml` in the project root; falls back to inline Zed settings.

## Development commands

```sh
mise dev:check     # clippy + tests (run this after every change)
mise dev:test      # cargo test (runs natively, not WASM)
mise dev:clippy    # cargo clippy -- -D warnings
mise dev:build     # cargo build --target wasm32-wasip1 --release
mise dev:format    # cargo fmt
mise dev:doc       # cargo doc --no-deps --open
```

Run a single test module: `cargo test <module_name>` (e.g. `cargo test config`).

## Architecture

Pure logic lives in four modules with no dependency on `zed_extension_api`:

| Module | Responsibility |
|--------|---------------|
| `src/settings.rs` | `GrimoireSettings` struct — serde + schemars |
| `src/platform.rs` | `asset_name(os, arch)`, `select_asset_url` — GitHub Release asset name and URL selection |
| `src/config.rs` | `generate_yaml`, `project_config_path`, `generate_config_file` — YAML generation and config path resolution |
| `src/binary.rs` | `system_path()`, `local_path()` — binary path resolution |
| `src/lib.rs` | `GrimoireExtension` — orchestrates the modules, implements `zed::Extension` |

`lib.rs` is the only file that uses the Zed WASM API. It has no unit tests.

### Binary resolution order

1. System-installed binary (Homebrew paths, `/usr/bin`)
2. Previously downloaded binary in extension work dir
3. Auto-download from `nicoladmin/mcp-grimoire-server` GitHub Releases

The downloaded version is pinned by `SERVER_VERSION` in `src/platform.rs`.
When releasing the extension, bump it to a tag that already exists as a
`mcp-grimoire-server` GitHub Release, otherwise `github_release_by_tag_name`
fails at runtime.

### Config resolution order

1. `.mcp-grimoire.yml` at project root → used directly (detected via the Zed worktree API, since the project root is not mounted in the WASM sandbox)
2. No config file → generate `generated-config.yml` in extension work dir from Zed settings

## Testing

`cargo test` compiles the crate as `rlib` (not `cdylib`) — tests run natively without a WASM runner. The four pure modules are the only ones with unit tests.

## WASM target

```sh
rustup target add wasm32-wasip1
cargo build --target wasm32-wasip1 --release
# Output: target/wasm32-wasip1/release/zed_mcp_grimoire.wasm
```

## Documentation conventions

- `///` on every `pub` item.
- `# Errors` section on every function returning `Result`.
- `# Panics` section if a function can panic.
- No comments that restate the function name.
