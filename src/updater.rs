use anyhow::Result;

use crate::{config, github, system, ui};

pub fn run() -> Result<()> {
    ui::clear_screen();
    ui::draw_header();
    ui::draw_section("BACKHAUL UPDATE MANAGER");

    let architecture = system::architecture();
    let installed_version = config::installed_version();
    let binary_installed = std::path::Path::new(config::BINARY_PATH).is_file();

    println!("Installed version : {installed_version}");
    println!("Detected platform : Linux/{architecture}");
    println!(
        "Binary status     : {}",
        if binary_installed {
            "installed"
        } else {
            "not installed"
        }
    );
    println!();

    ui::info("Fetching Backhaul releases from GitHub...");

    let releases = match github::list_releases() {
        Ok(releases) => releases,
        Err(error) => {
            ui::error(&format!("Could not fetch Backhaul releases: {error:#}"));
            println!();
            ui::wait_for_enter()?;
            return Ok(());
        }
    };

    if releases.is_empty() {
        ui::warning("GitHub did not return any published releases.");
        println!();
        ui::wait_for_enter()?;
        return Ok(());
    }

    let latest_stable_index = releases.iter().position(|release| !release.prerelease);

    println!("Available releases:");
    println!();

    for (index, release) in releases.iter().enumerate() {
        let compatible = github::asset_for_architecture(release, architecture).is_some();
        let latest = latest_stable_index == Some(index);
        let release_kind = if release.prerelease {
            " [PRE-RELEASE]"
        } else {
            ""
        };
        let latest_label = if latest { " [LATEST STABLE]" } else { "" };
        let asset_label = if compatible {
            format!("Linux/{architecture}")
        } else {
            "no compatible Linux asset".to_owned()
        };
        let title = release.name.as_deref().unwrap_or(&release.tag_name);
        let date = release
            .published_at
            .as_deref()
            .and_then(|value| value.get(0..10))
            .unwrap_or("date unknown");

        println!(
            " {:>2}) {:<14} {}{}{}",
            index + 1,
            release.tag_name,
            title,
            release_kind,
            latest_label
        );
        println!("     Published: {date} | Asset: {asset_label}");
    }

    println!();
    println!("  0) Back");
    println!();

    let selected_index = loop {
        let Some(input) = ui::prompt_line(&format!(
            "Select a release to install [0-{}]: ",
            releases.len()
        ))?
        else {
            return Ok(());
        };

        match input.parse::<usize>() {
            Ok(0) => return Ok(()),
            Ok(value) if (1..=releases.len()).contains(&value) => break value - 1,
            _ => ui::error("Invalid selection. Choose a listed release number or 0."),
        }
    };

    let selected_release = &releases[selected_index];
    if github::asset_for_architecture(selected_release, architecture).is_none() {
        ui::error(&format!(
            "{} does not provide a compatible Linux/{architecture} archive.",
            selected_release.tag_name
        ));
        println!();
        ui::wait_for_enter()?;
        return Ok(());
    }

    if binary_installed && installed_version == selected_release.tag_name {
        ui::success(&format!(
            "Backhaul {} is already installed.",
            selected_release.tag_name
        ));
        println!();
        ui::wait_for_enter()?;
        return Ok(());
    }

    println!();
    let Some(confirmation) = ui::prompt_line(&format!(
        "Install Backhaul {}? Existing tunnel TOML files will not be changed. [y/N]: ",
        selected_release.tag_name
    ))?
    else {
        return Ok(());
    };

    if !matches!(confirmation.as_str(), "y" | "Y" | "yes" | "YES" | "Yes") {
        ui::warning("Installation cancelled.");
        println!();
        ui::wait_for_enter()?;
        return Ok(());
    }

    if !system::is_root() {
        ui::error("Installing into /opt/backhaul-manager requires root permissions.");
        ui::info("Exit the program and run it with sudo, then choose Update again.");
        println!();
        ui::wait_for_enter()?;
        return Ok(());
    }

    println!();
    ui::info(&format!(
        "Downloading and verifying {} for Linux/{architecture}...",
        selected_release.tag_name
    ));

    match github::install_release(selected_release, architecture) {
        Ok(binary_path) => {
            ui::success(&format!(
                "Backhaul {} was installed successfully.",
                selected_release.tag_name
            ));
            println!("Binary: {}", binary_path.display());

            let backup = std::path::Path::new(config::BIN_DIR).join("backhaul.previous");
            if backup.is_file() {
                println!("Previous binary backup: {}", backup.display());
            }

            ui::info("Existing tunnel TOML files and systemd services were left unchanged.");
        }
        Err(error) => {
            ui::error(&format!("Backhaul installation failed: {error:#}"));
            ui::warning("The currently installed binary was preserved unless rollback itself reported an error.");
        }
    }

    println!();
    ui::wait_for_enter()?;
    Ok(())
}
