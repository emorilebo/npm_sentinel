use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use anyhow::{Context, Result};
use colored::*;

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct PackageJson {
    pub name: Option<String>,
    pub version: Option<String>,
    pub scripts: Option<HashMap<String, String>>,
    pub dependencies: Option<HashMap<String, String>>,
    #[serde(rename = "devDependencies")]
    pub dev_dependencies: Option<HashMap<String, String>>,
}

pub struct Analyzer {
    suspicious_patterns: Vec<&'static str>,
    verbose: bool,
}

impl Analyzer {
    pub fn new(verbose: bool) -> Self {
        Analyzer {
            suspicious_patterns: vec![
                "curl", "wget", "base64", "eval", "| bash", "| sh", "cmd.exe", "powershell",
                "socket", "net", "dns", // common in exfiltration
            ],
            verbose,
        }
    }

    pub fn analyze_package(&self, path: &Path) -> Result<Option<String>> {
        let file_content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read package.json at {:?}", path))?;

        let package_json: PackageJson = serde_json::from_str(&file_content)
            .with_context(|| "Failed to parse package.json")?;

        let name = package_json.name.clone();
        println!("Analyzing package: {}", name.as_deref().unwrap_or("unnamed").blue());

        if let Some(scripts) = &package_json.scripts {
            self.check_scripts(scripts);
        } else {
            println!("{}", "No scripts found.".green());
        }

        Ok(name)
    }

    fn check_scripts(&self, scripts: &HashMap<String, String>) {
        let lifecycle_events = ["preinstall", "install", "postinstall", "prepublish", "prepublishOnly"];

        for (name, command) in scripts {
            let is_lifecycle = lifecycle_events.contains(&name.as_str());
            
            if is_lifecycle {
                println!("{}", format!("  [INFO] Lifecycle script found: '{}'", name).yellow());
            }

            let mut suspicious = false;
            for pattern in &self.suspicious_patterns {
                if command.contains(pattern) {
                    println!(
                        "{}",
                        format!("  [WARNING] Suspicious pattern '{}' found in script '{}': {}", pattern, name, command)
                            .red()
                            .bold()
                    );
                    suspicious = true;
                }
            }

            if !suspicious && is_lifecycle && self.verbose {
                 println!("    Command: {}", command);
            }
        }
    }
}
