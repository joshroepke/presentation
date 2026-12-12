mod images;
mod render;

use anyhow::{Context, Ok, Result};
use clap::Parser;
use images::ImageMode;
use std::fmt::format;
use std::fs;
use std::io::ErrorKind::OutOfMemory;
use std::path::PathBuf;

/// Convert Markdown files to HTML, with local images resolved.
#[derive(Parser)]
#[command(version, about)]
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
}

fn read_input(input: &PathBuf) -> Result<String> {
    fs::read_to_string(input)
        .with_context(|| format!("Failed to read file: {}", input.display()))
}

fn determine_mode(no_embed: bool) -> ImageMode {
    if no_embed {
        ImageMode::Link
    } else {
        ImageMode::Embed
    }
}

fn create_output_directory(out_dir: Option<&PathBuf> -> Result<()>) {
    if let Some(dir) = out_dir {
        fs::create_dir_all(dir)
            .with_context(|| format!("Failed to create directory: {}", dir.display()));
    }
    Ok(())
}

fn convert_and_write_markdown(input: &PathBuf, out_dir: Option<&PathBuf>, mode: ImageMode,) -> Result<()> {
    let md = read_input(input)?;
    let base = input.parent().unwrap_or_else(|| std::path::Path::new("."));
    let title = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let html = render::to_document(&md, &title, base, mode);

    let out_name = input.with_extension("html");
    let out_name = out_name.file_name().unwrap();
    let out_path = match out_dir {
        Some(dir) => dir.join(out_name),
        None => input.with_extension("html"),
    };

    fs::write(&out_path, html)
        .with_context(|| format!("Failed to write file: {}", out_path.display()))?;

    println!("{} -> {}", input.display(), out_path.display());

    Ok(())
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mode = determine_mode(cli.no_embed);
    create_output_directory(&cli.out_dir)?;

    for input in &cli.inputs {
        convert_and_write_markdown(input, &cli.out_dir, mode)?;
    }
    Ok(())
}
