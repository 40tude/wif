// src/lib.rs

pub mod search;

use crate::search::search_in_files;
use clap::Parser;
use std::error::Error;

/// Command-line arguments
#[derive(Parser, Debug)]
#[command(author, version, about = "Words In Files | Search for a word in files with a specific extension.")]
pub struct Cli {
    /// Word to search for
    #[arg(short = 'w', long = "word")]
    pub word: String,

    /// Extension to filter files by (e.g. rs, txt)
    #[arg(short = 'x', long = "ext")]
    pub ext: String,

    /// Show all matching lines (default: only the first one)
    #[arg(short = 'a', long = "all", default_value_t = false)]
    pub all: bool,

    /// Ignore case when searching (default: case-sensitive)
    #[arg(short = 'i', long = "ignore-case", default_value_t = false)]
    pub ignore_case: bool,
}

pub fn run(cli: &Cli) -> Result<(), Box<dyn Error>> {
    search_in_files(&cli.word, &cli.ext, cli.all, cli.ignore_case)?;
    Ok(())
}
