mod app;
mod input;
mod ui;

use anyhow::Result;

fn main() -> Result<()> {
    app::run()
}
