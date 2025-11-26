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

    /// Enable verbose output
    #[arg(short, long)]
    verbose: bool,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();

    println!("{}", "npm-sentinel: Starting analysis...".green().bold());
    if args.verbose {
        println!("Target: {}", args.path);
    }

    let analyzer = analyzer::Analyzer::new(args.verbose);
    let path = std::path::Path::new(&args.path);

    let registry = registry::RegistryClient::new();

    let result = if path.is_dir() {
        let package_json_path = path.join("package.json");
        if package_json_path.exists() {
             analyze_and_check(&analyzer, &registry, &package_json_path).await
        } else {
            println!("{}", "No package.json found in the specified directory.".red());
            Ok(())
        }
    } else {
        analyze_and_check(&analyzer, &registry, path).await
    };

    if let Err(e) = result {
        println!("{}", format!("Error: {}", e).red().bold());
        std::process::exit(1);
    }

    println!("{}", "\nAnalysis complete.".green().bold());
}

async fn analyze_and_check(analyzer: &analyzer::Analyzer, registry: &registry::RegistryClient, path: &std::path::Path) -> Result<()> {
    if let Some(name) = analyzer.analyze_package(path)? {
        println!("Checking registry for '{}'...", name.cyan());
        registry.fetch_package_info(&name).await?;
    }
    Ok(())
}
