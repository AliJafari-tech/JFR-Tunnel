mod app;
mod config;
mod create_backhaul;
mod github;
mod menu;
mod system;
mod systemd;
mod tunnel_menu;
mod tunnels;
mod ui;
mod updater;

use anyhow::Result;

fn main() -> Result<()> {
    app::App::new().run()
}
