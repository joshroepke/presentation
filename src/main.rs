mod images;
mod present;
mod remote;
mod render;

use anyhow::{ensure, Context, Ok, Result};
use clap::Parser;
use images::ImageMode;
use std::fs;
use std::path::{Path, PathBuf};

/// Convert Markdown files to HTML, with local images resolved.
#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Markdown files to convert
    #[arg(required = true)]
    inputs: Vec<PathBuf>,

    /// Output directory (default: next to each input file)
    #[arg(short, long)]
    out_dir: Option<PathBuf>,

    /// Link images by path instead of embedding them as base64
    #[arg(long)]
    no_embed: bool,

    /// Present the first input in the terminal
    #[arg(short, long)]
    present: bool,
}

fn output_path(input: &Path, out_dir: Option<&Path>) -> Result<PathBuf> {
    let html = input.with_extension("html");
    Ok(match out_dir {
        Some(dir) => dir.join(html.file_name().context("input has no file name")?),
        None => html,
    })
}

fn convert(input: &Path, out_dir: Option<&Path>, mode: ImageMode) -> Result<()> {
    let out_path = output_path(input, out_dir)?;
    // Catchese the simple case; differently spelled paths would need canonicalizing.
    ensure!(
        out_path != input,
        "refusing to overwrite input {}",
        input.display()
    );

    let md = fs::read_to_string(input)
        .with_context(|| format!("Failed to read file: {}", input.display()))?;
    let base = input.parent().unwrap_or(Path::new("."));
    let title = input.file_stem().unwrap_or_default().to_string_lossy();
    let html = render::to_document(&md, &title, base, mode);

    fs::write(&out_path, html)
        .with_context(|| format!("Failed to write file: {}", out_path.display()))?;
    println!("{} -> {}", input.display(), out_path.display());
    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    if cli.present {
        return present::run(&cli.inputs[0]);
    }
    let mode = if cli.no_embed {
        ImageMode::Link
    } else {
        ImageMode::Embed
    };
    let out_dir = cli.out_dir.as_deref();

    if let Some(dir) = out_dir {
        fs::create_dir_all(dir)
            .with_context(|| format!("Failed to create directory: {}", dir.display()))?;
    }

    for input in &cli.inputs {
        convert(input, out_dir, mode)?;
    }
    Ok(())
}
