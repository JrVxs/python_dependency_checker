use anyhow::{Context, Ok, Result};
use clap::Parser;
use python_dependency_checker::ReqList;

#[derive(Parser)]
struct Cli {
    // The path to read the file
    path: std::path::PathBuf,
}

fn main() -> Result<()> {
    let args: Cli = Cli::parse();
    let content: String = std::fs::read_to_string(&args.path)
        .with_context(|| format!("Could not read file `{}`", args.path.display()))?;

    let result: ReqList = python_dependency_checker::find_lines(&content);
    println!("{}", result);
    Ok(())
}
