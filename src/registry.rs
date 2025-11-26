use anyhow::{Context, Result};
use colored::*;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Deserialize, Debug)]
struct RegistryResponse {
    time: HashMap<String, String>,
}

pub struct RegistryClient {
    client: reqwest::Client,
}

impl RegistryClient {
    pub fn new() -> Self {
        RegistryClient {
            client: reqwest::Client::new(),
        }
    }

    pub async fn fetch_package_info(&self, name: &str) -> Result<()> {
        let url = format!("https://registry.npmjs.org/{}", name);
        let resp = self.client.get(&url).send().await?;

        if resp.status().is_success() {
            let data: RegistryResponse = resp.json().await?;
            if let Some(created) = data.time.get("created") {
                println!("  Package created: {}", created.cyan());
                // TODO: Add logic to check if created recently (e.g., < 7 days)
            }
            if let Some(modified) = data.time.get("modified") {
                println!("  Last modified: {}", modified.cyan());
            }
        } else {
            println!("{}", format!("  [WARNING] Failed to fetch metadata for '{}': {}", name, resp.status()).yellow());
        }

        Ok(())
    }
}
