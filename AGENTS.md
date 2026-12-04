# Repository Guidelines

## Project Structure & Module Organization

This Rust 2024 workspace has three members: `crates/vtx-core` contains terminal sessions, settings, colors, and theme loading; `crates/vtx-term` contains egui terminal views and rendering; `app` contains the desktop application and window/tab integration. Unit tests live beside implementation in `#[cfg(test)]` modules. Theme fixtures belong under a crate's `tests/fixtures/`; sample iTerm2 themes are at the repository root.

Keep process and terminal-state work out of the UI frame. Keep egui presentation in `vtx-term` or `app`, and preserve clear boundaries between session ownership, rendering, and application lifecycle.

## Build, Test, and Development Commands

Run commands from the repository root:

- `cargo build` — build all workspace packages.
- `cargo run -p app` — launch the desktop app.
- `cargo test --workspace` — run all unit and integration tests.
- `cargo test -p vtx-core` — run core tests only.
- `cargo fmt --check` — verify Rust formatting; use `cargo fmt` to apply it.
- `cargo clippy --workspace --all-targets` — run Clippy across packages and test targets.
- `ast-grep test` — run the structural lint rule tests; `ast-grep scan` checks the repository.

## Coding Style & Naming Conventions

Use four spaces for Rust indentation, LF line endings, and a 100-column width (`rustfmt.toml`). Follow Rust naming conventions: `UpperCamelCase` types, `snake_case` functions/modules, and `SCREAMING_SNAKE_CASE` constants. Keep imports at module scope; the ast-grep rule rejects block-local `use` declarations. Prefer small, UI-independent core APIs and explicit error handling for PTY/session operations.

## Testing Guidelines

Add focused tests in the module's `#[cfg(test)]` block and name them for observable behavior, such as `session_parses_pty_output_into_terminal_grid`. Run the narrow package test while iterating, then `cargo test --workspace` before submitting. PTY behavior can vary by platform; keep platform-specific assumptions explicit.

## Commit & Pull Request Guidelines

Recent history uses Conventional Commit subjects with optional scopes, for example `feat(core): ...`, `docs(vtx-core): ...`, and `chore(astgrep): ...`. Keep commits focused. Pull requests should summarize the behavior change, link related issues when available, list validation commands and results, and include screenshots for visible UI changes.
