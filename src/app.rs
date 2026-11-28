use anyhow::Result;

use crate::{
    menu::{self, MenuAction},
    ui, updater,
};

pub struct App;

impl App {
    pub fn new() -> Self {
        Self
    }

    pub fn run(&self) -> Result<()> {
        let items = menu::main_menu_items();

        loop {
            ui::clear_screen();
            ui::draw_header();
            ui::draw_main_menu(&items);

            let Some(selection) = ui::prompt_choice(items.len())? else {
                ui::show_goodbye();
                break;
            };

            if selection == 0 {
                continue;
            }

            let Some(item) = items.get(selection - 1) else {
                continue;
            };

            match item.action {
                MenuAction::CreateIran => {
                    ui::show_placeholder("CREATE IRAN", "Create the Iran-side Backhaul tunnel.")?
                }
                MenuAction::CreateKharej => ui::show_placeholder(
                    "CREATE KHAREJ",
                    "Create the Kharej-side Backhaul tunnel.",
                )?,
                MenuAction::ManageTunnels => ui::show_placeholder(
                    "MANAGE TUNNELS",
                    "Inspect backhaul-<name>.service instances and their TOML files.",
                )?,
                MenuAction::Update => updater::run()?,
                MenuAction::Exit => {
                    ui::show_goodbye();
                    break;
                }
            }
        }

        Ok(())
    }
}
