mod app;
mod config;
mod github;
mod menu;
mod system;
mod systemd;
mod tunnels;
mod tunnel_menu;
mod ui;
mod updater;

use anyhow::Result;

fn main() -> Result<()> {
    app::App::new().run()
}
