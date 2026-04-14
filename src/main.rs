mod cli;
mod project;
mod templates;

use clap::Parser;
use crate::cli::Args;
use crate::project::ProjectBuilder;

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    let builder = ProjectBuilder::new(&args);
    builder.run()?;
    Ok(())
}
