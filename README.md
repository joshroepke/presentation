# presentation

Turn a Markdown file into either a standalone HTML page or a slideshow that runs in your terminal, with images, video and a phone remote.

## Requirements

- Rust (to build)
- A terminal that supports Kitty graphics protocol, such as [Ghostty](https://ghostty.org), for `--present`
- [`mpv`](https://mpv.io) for video slides (`brew install mpv`)

## Install

```sh
cargo install --path .
```

This puts `presentation` in `~/.cargo/bin`. If your shell can't find it, add this to `~/.zshrc`:

```sh
export PATH="$HOME/.cargo/bin/:$PATH"
```

Re-run `cargo install --path .` after changing the code.

## Usage

### Convert to HTML

```sh
presentation notes.md # writes notes.html next to the input
presentation a.md b.md --out-dir out # writes into a directory
presentation notes.md --no-embed # link images instead of embedding them
```

### Present in the terminal

```sh
presentation slides.md --present
```

## Writing slides

```markdown
# A big centred title

Some text.

![a photo](images/photo.png) ![another](images/other.png)


---

![demo](videos/demo.mp4)
```

- `---` starts a new slide. **Leave a blank line above it**, otherwise Markdown treats it as a heading underline.
- `#` headings are drawn as large text. Other headings are normal text.
- Several images in one slide are placed side by side.
- Video files (`.mp4`, `.mov`, `webm`, `.mkv`) play with `mpv` when you press `p`. One video per slide.
- Image and video paths are relative to the Markdown file.

## Controls 

| Key | Action |
| Right, Space | Next Slide |
| Left | Previous slide |
| `p` | Play the slide's video |
| `q`, Esc | Quit |

## Phone remote

While presenting, a web server starts on port 8080. Open it in your phone's browser to get Prev, Next, Play and Quit buttons.

By default the address uses your local network IP and a random token that changes every run. For a stable address, for example over Tailscale, set: 

```sh
REMOTE_HOST=100.x.x.x REMOTE_TOKEN:supersecret \
  presentation slides.md --present
```
Anyone who has the address can control your slides so keep a private token.

## Limitations

- Video plays through `mpv` in the terminal and is choppier than a normal player.
- One video per slide, and the phone can't stop a video early.

## How it works

- `images.rs`: resolves image paths and embeds them as base64 for html output
- `render.rs`: Markdown to HTML using `pulldown-cmark` 
- `present.rs`: the terminal slideshow (`ratatui`, `ratatui-image`, `tui-big-text`)
- `remote.rs`: the phone remote web server (`tiny_http`)
- `main.rs`: command-line arguments (`clap`) and error handling (`anyhow`)

## Development

```sh
cargo check # type-check without building; fix the first error and re-run since one error can cause or hide others
cargo test # run the tests in render.rs
cargo clippy # lints (install with: rustup component add clippy)
cargo fmt # format the code
```

To `try` changes with installing, use `--` to separate your arguments from Cargo's:

```sh
cargo run --release -- README.md
cargo run --release -- README.md --out-dir out --no-embed
cargo run --release --slides.md --present
```

