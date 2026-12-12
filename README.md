# presentation

A Rust apploication that converts Markdown files to HTML, handling image paths
relative to the input files. Here's a breakdown of what the code does.

## Functionality

1. Modularization:
   - The code is modularized with two modules: `images` and `render`. 

2. Dependencies:
   - Uses `anyhow` for error handling.
   - Uses `clap` for command-line argument parsing.
   - Uses `std::fs` and `std::path` for file operations.

3. Command-Line Arguments:
   - The application accepts multiple Markdown files as input.
   - Supports an optional output directory (--output-dir).
   - Allows the user to choose whether to link images by path (--no-embed) or embed them as base64.

4. Markdown Conversion:
   - Reads each Markdown file.
   - Determines the base directory for image paths.
   - Converts the Markdown to HTML using the `render::to_document` function.
   - Writes the HTML output to a file in the specified or default directory.

---
`cargo check`  - this type checks the code without producing a binary, so it's the quickest way to find errors. Fix the first one and rerun, since once error can cause or hide others.

Once that passes:

```bash
cargo test              # builds and runs the tests in render.rs
cargo clippy            # lints for common mistakes and style issues
cargo run -- README.md  # converts a real life 
cargo run -- README.md --out-dir out --no-embed
```

The `--` separates your program's arguments from Cargo's. If `clippy` isn't installed, run `rustup component add clippy`. 

If you see "unresolved import" errors, you're missing dependencies. This adds them:

```bash
cargo add anyhow base64 mime_guess pulldown-cmark
cargo add clap --features derive
```
