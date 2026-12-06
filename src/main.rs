mod images;
mod render;

use anyhow::{Context, Result};
use clap::Parser;
use images::ImageMode;
use std::fs;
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

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mode = if cli.no_embed {
        ImageMode::Link
    } else {
        ImageMode::Embed
    };

    if let Some(dir) = &cli.out_dir {
        fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }

    for input in &cli.inputs {
        let md =
            fs::read_to_string(input).with_context(|| format!("reading {}", input.display()))?;
        // Image paths in Markdown are relative to the file that contains them.
        let base = input.parent().unwrap_or_else(|| std::path::Path::new("."));
        let title = input
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();

        let html = render::to_document(&md, &title, base, mode);

        let out_name = input.with_extension("html");
        let out_name = out_name.file_name().unwrap();
        let out_path = match &cli.out_dir {
            Some(dir) => dir.join(out_name),
            None => input.with_extension("html"),
        };
        fs::write(&out_path, html).with_context(|| format!("writing {}", out_path.display()))?;
        println!("{} -> {}", input.display(), out_path.display());
    }
    Ok(())
}
