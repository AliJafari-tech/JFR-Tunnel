mod app;
mod config;
mod github;
mod menu;
mod system;
mod systemd;
mod tunnels;
mod ui;

use anyhow::Result;

fn main() -> Result<()> {
    app::App::new().run()
}
