use clap::Parser; 
use anyhow::{Context, Result};

#[derive(Parser)]
struct Cli {
    // Pattern to look for
    pattern: String,
    // The path to read the file
    path: std::path::PathBuf,
}


fn main() -> Result<()> {
    let args = Cli::parse(); 

    let content = std::fs::read_to_string(&args.path)
        .with_context(|| format!("Could not read file `{}`", args.path.display()))?;


    for line in content.lines(){
        if line.contains(&args.pattern){
            println!("{}", line)
        }
    }

    Ok(())
}
