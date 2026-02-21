mod layout;
mod model;
mod parse;
mod render;

use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;

#[derive(Parser)]
#[command(
    name = "archigram",
    about = "Text-to-SVG architecture diagram renderer"
)]
struct Cli {
    /// Input .archigram file
    input: PathBuf,

    /// Output SVG file (defaults to <input>.svg)
    #[arg(short, long)]
    output: Option<PathBuf>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let input_text =
        std::fs::read_to_string(&cli.input).with_context(|| format!("reading {:?}", cli.input))?;

    let diagram = parse::parse(&input_text).context("parsing diagram")?;
    let laid_out = layout::layout(&diagram);
    let svg = render::render(&laid_out);

    let output_path = cli
        .output
        .unwrap_or_else(|| cli.input.with_extension("svg"));
    std::fs::write(&output_path, &svg).with_context(|| format!("writing {:?}", output_path))?;

    eprintln!("Wrote {}", output_path.display());
    Ok(())
}
