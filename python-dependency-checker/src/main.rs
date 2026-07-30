use clap::Parser; 
use anyhow::{Context, Result};
use std::io::{self, Stdout, Write};
mod client;

#[derive(Parser)]
struct Cli {
    // Pattern to look for
    pattern: String,
    // The path to read the file
    path: std::path::PathBuf,
}


fn main() -> Result<()> {
    let stdout: Stdout = io::stdout();
    let mut handle = io::BufWriter::new(stdout);


    let args: Cli = Cli::parse(); 

    let content: String = std::fs::read_to_string(&args.path)
        .with_context(|| format!("Could not read file `{}`", args.path.display()))?;


    let extension: Option<&std::ffi::OsStr> = args.path.extension();

    writeln!(handle, "{:?}", extension)?;

    client::call_client();

    for line in content.lines(){
        if line.contains(&args.pattern){
            writeln!(handle, "{}", line)?;
        }
    }

    handle.flush()?;

    Ok(())
}
