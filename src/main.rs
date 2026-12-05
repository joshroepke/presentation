mod images;
mod render;

use anyhow::{Context, Result};
use clap::Parser;
use images::ImageMode;
use std::fs;
use std::path::PathBuf;

/// Conevrt Markdown files to HTLM, with local images resolved.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Markdown files to convert
    #[arg(required = true)]
    inputs: Vec<PathBuf>,

    /// Output directory (default: next to each input file)
    #[arg(short, long)]
    out_dir: Option<PathBuf>,

    /// Link images by path instead of embbedding them as base64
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
}
