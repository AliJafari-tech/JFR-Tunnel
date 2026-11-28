use anyhow::Result;

use crate::{
    system,
    systemd::{self, ServiceAction, UnitStatus},
    tunnels::{self, Tunnel},
    ui,
};

pub fn run() -> Result<()> {
    loop {
        ui::clear_screen();
        ui::draw_header();
        ui::draw_section("MANAGE TUNNELS");

        let tunnels = match tunnels::discover() {
            Ok(tunnels) => tunnels,
            Err(error) => {
                ui::error(&format!("Could not load tunnel inventory: {error:#}"));
                ui::wait_for_enter()?;
                return Ok(());
            }
        };

        if tunnels.is_empty() {
            ui::info("No managed Backhaul tunnel configs were found.");
            ui::info(&format!("Config directory: {}", crate::config::CONFIG_DIR));
            ui::draw_menu_footer();
            ui::prompt_choice_with_back(0)?;
            return Ok(());
        }

        for (index, tunnel) in tunnels.iter().enumerate() {
            let details = match systemd::unit_status(&tunnel.service_name) {
                Ok(status) => format!(
                    "{} | {} | enabled: {}",
                    tunnel.role.label(),
                    status.active,
                    status.enabled
                ),
                Err(error) => format!("{} | status unavailable: {error}", tunnel.role.label()),
            };
            ui::menu_item(index + 1, &tunnel.name, &details);
        }
        ui::draw_menu_footer();

        let Some(choice) = ui::prompt_choice_with_back(tunnels.len())? else {
            return Ok(());
        };
        if choice == 0 {
            return Ok(());
        }
        let Some(tunnel) = tunnels.get(choice - 1) else {
            continue;
        };
        manage_one(tunnel)?;
    }
}

fn manage_one(tunnel: &Tunnel) -> Result<()> {
    loop {
        ui::clear_screen();
        ui::draw_header();
        ui::draw_section(&format!("TUNNEL / {}", tunnel.name));
        ui::draw_info_row("Role", tunnel.role.label());
        ui::draw_info_row("Config", &tunnel.config_path.display().to_string());
        ui::draw_info_row("Service", &tunnel.service_name);
        match systemd::unit_status(&tunnel.service_name) {
            Ok(status) => draw_status(&status),
            Err(error) => ui::warning(&format!("Could not read systemd state: {error:#}")),
        }

        println!();
        ui::menu_item(1, "Start", "start this tunnel service");
        ui::menu_item(2, "Stop", "stop this tunnel service");
        ui::menu_item(3, "Restart", "restart this tunnel service");
        ui::menu_item(4, "Enable", "start automatically at boot");
        ui::menu_item(5, "Disable", "do not start automatically at boot");
        ui::menu_item(6, "View logs", "show the latest 50 journal entries");
        ui::draw_menu_footer();

        let Some(choice) = ui::prompt_choice_with_back(6)? else {
            return Ok(());
        };
        if choice == 0 {
            return Ok(());
        }
        if choice == 6 {
            if let Err(error) = systemd::show_logs(&tunnel.service_name) {
                ui::error(&format!("Could not read service logs: {error:#}"));
            }
            ui::wait_for_enter()?;
            continue;
        }

        if !system::is_root() {
            ui::error("Changing a system service requires root permissions.");
            ui::info("Exit Backhaul GUI and run it with sudo, then retry.");
            ui::wait_for_enter()?;
            continue;
        }

        let action = match choice {
            1 => ServiceAction::Start,
            2 => ServiceAction::Stop,
            3 => ServiceAction::Restart,
            4 => ServiceAction::Enable,
            5 => ServiceAction::Disable,
            _ => continue,
        };
        match systemd::operate(&tunnel.service_name, action) {
            Ok(()) => ui::success("systemd operation completed successfully."),
            Err(error) => ui::error(&format!("systemd operation failed: {error:#}")),
        }
        ui::wait_for_enter()?;
    }
}

fn draw_status(status: &UnitStatus) {
    ui::draw_info_row("Load state", &status.load);
    ui::draw_info_row("Active state", &status.active);
    ui::draw_info_row("Enabled", &status.enabled);
}
