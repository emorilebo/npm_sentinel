mod analyzer;
mod registry;

use clap::Parser;
use colored::*;
use anyhow::Result;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to the package.json file or directory to analyze
    #[arg(short, long, default_value = ".")]
    path: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    println!("{}", "npm-sentinel: Starting analysis...".green().bold());
    println!("Target: {}", args.path);

    let analyzer = analyzer::Analyzer::new();
    let path = std::path::Path::new(&args.path);

    let registry = registry::RegistryClient::new();

    if path.is_dir() {
        let package_json_path = path.join("package.json");
        if package_json_path.exists() {
             if let Ok(Some(name)) = analyzer.analyze_package(&package_json_path) {
                 println!("Checking registry for '{}'...", name);
                 registry.fetch_package_info(&name).await?;
             }
        } else {
            println!("{}", "No package.json found in the specified directory.".red());
        }
    } else {
        if let Ok(Some(name)) = analyzer.analyze_package(path) {
             println!("Checking registry for '{}'...", name);
             registry.fetch_package_info(&name).await?;
        }
    }

    Ok(())
}
