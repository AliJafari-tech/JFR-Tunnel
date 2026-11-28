use anyhow::{Context, Result};
use serde::Deserialize;
use std::time::Duration;

const RELEASES_URL: &str = "https://api.github.com/repos/Musixal/Backhaul/releases";

#[derive(Debug, Deserialize)]
pub struct Release {
    pub tag_name: String,
    pub name: Option<String>,
    pub assets: Vec<ReleaseAsset>,
}

#[derive(Debug, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub browser_download_url: String,
}

pub fn list_releases() -> Result<Vec<Release>> {
    reqwest::blocking::Client::builder()
        .user_agent(concat!("backhaul-gui/", env!("CARGO_PKG_VERSION")))
        .timeout(Duration::from_secs(30))
        .build()
        .context("Failed to create GitHub HTTP client")?
        .get(RELEASES_URL)
        .send()
        .context("Failed to contact GitHub Releases API")?
        .error_for_status()
        .context("GitHub Releases API returned an unsuccessful status")?
        .json::<Vec<Release>>()
        .context("Failed to parse GitHub releases response")
}

pub fn asset_for_architecture<'a>(
    release: &'a Release,
    architecture: &str,
) -> Option<&'a ReleaseAsset> {
    let aliases: &[&str] = match architecture {
        "amd64" | "x86_64" => &["amd64", "x86_64"],
        "arm64" | "aarch64" => &["arm64", "aarch64"],
        _ => return None,
    };

    release.assets.iter().find(|asset| {
        let name = asset.name.to_ascii_lowercase();
        name.contains("linux")
            && name.ends_with(".tar.gz")
            && aliases.iter().any(|alias| name.contains(alias))
    })
}

#[cfg(test)]
mod tests {
    use super::{asset_for_architecture, Release, ReleaseAsset};

    #[test]
    fn selects_linux_asset_for_amd64() {
        let release = Release {
            tag_name: "v0.0.0".to_owned(),
            name: None,
            assets: vec![
                ReleaseAsset {
                    name: "backhaul_linux_arm64.tar.gz".to_owned(),
                    browser_download_url: "https://example.invalid/arm64".to_owned(),
                },
                ReleaseAsset {
                    name: "backhaul_linux_amd64.tar.gz".to_owned(),
                    browser_download_url: "https://example.invalid/amd64".to_owned(),
                },
            ],
        };

        assert_eq!(
            asset_for_architecture(&release, "amd64").map(|asset| asset.name.as_str()),
            Some("backhaul_linux_amd64.tar.gz")
        );
    }

    #[test]
    fn rejects_unsupported_architecture() {
        let release = Release {
            tag_name: "v0.0.0".to_owned(),
            name: None,
            assets: Vec::new(),
        };

        assert!(asset_for_architecture(&release, "riscv64").is_none());
    }
}
