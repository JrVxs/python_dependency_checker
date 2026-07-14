use clap::Parser; 

#[derive(Parser)]
struct Cli {
    // Pattern to look for
    pattern: String,
    // The path to read the file
    path: std::path::PathBuf,
}


fn main() {
    let args = Cli::parse(); 
    
    println!("pattern: {:?}, path {:?}", args.pattern, args.path);

}
