# AGENTS.md

Rust binary crate: converts Markdown files (with images) to HTML. `clap` CLI, `pulldown-cmark` for rendering, `base64`/`mime_guess` for embedding images, `anyhow` for errors.

## Commands

- `cargo build` / `cargo run -- <files...>`
- `cargo test` (no tests exist yet)
- `cargo clippy --all-targets` and `cargo fmt` for lint/format
- Run a single test (once tests exist): `cargo test <name>`

## Current state (skeleton, does not compile yet)

- `Cargo.toml` has a typo: `clap = { vesion = "=4.4.18", ... }` — must be `version`. The manifest currently fails to parse (`cargo metadata` errors).
- `src/render.rs:1` imports `create::images` — should be `crate::images`.
- `src/main.rs` parses CLI but has no conversion logic and an incomplete return (`fn main() -> Result<()>` with no tail expression).
- `src/images.rs` and parts of `render.rs` (`CSS` const) are stubs.
- `Cargo.lock` is empty (0 bytes).

Fixing the manifest typo is a prerequisite for any build/test command to work.

## Layout

- `src/main.rs` — CLI definition (inputs, `--out-dir`/`-o`, `--no-embed`) and entrypoint.
- `src/images.rs` — `ImageMode` (`Embed` base64 vs `Link` path) and image resolution.
- `src/render.rs` — Markdown → HTML via `pulldown-cmark`; `CSS` const holds inline styles.
