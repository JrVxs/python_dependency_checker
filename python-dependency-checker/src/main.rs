use clap::{Parser}; 
use std::io::{self, Stdout};
use anyhow::{Context, Ok, Result};


#[derive(Parser)]
struct Cli {
    // Pattern to look for
    pattern: String,
    // The path to read the file
    path: std::path::PathBuf,
}


fn main() -> Result<()> {

    let args: Cli = Cli::parse();

    let stdout: Stdout = io::stdout();
    let handle = io::BufWriter::new(stdout);


    let content: String = std::fs::read_to_string(&args.path)
        .with_context(|| format!("Could not read file `{}`", args.path.display()))?;

    python_dependency_checker::find_lines(&content,&args.pattern, handle)?;

    Ok(())
}
