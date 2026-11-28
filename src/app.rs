use anyhow::Result;

use crate::{input, ui};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MenuAction {
    CreateIran,
    CreateKharej,
    ManageTunnels,
    Update,
    Exit,
}

#[derive(Debug, Clone, Copy)]
struct MenuItem {
    label: &'static str,
    description: &'static str,
    action: MenuAction,
}

// Extend the menu by adding a MenuItem and its matching MenuAction handler.
// Numbers are generated automatically; do not hard-code menu numbers.
const MAIN_MENU: &[MenuItem] = &[
    MenuItem {
        label: "Create Iran",
        description: "create a new Iran-side tunnel",
        action: MenuAction::CreateIran,
    },
    MenuItem {
        label: "Create Kharej",
        description: "configure the Kharej-side tunnel",
        action: MenuAction::CreateKharej,
    },
    MenuItem {
        label: "Manage Tunnels",
        description: "tunnels, status, services and logs",
        action: MenuAction::ManageTunnels,
    },
    MenuItem {
        label: "Update",
        description: "check and install Backhaul updates",
        action: MenuAction::Update,
    },
    MenuItem {
        label: "Exit",
        description: "exit Backhaul GUI",
        action: MenuAction::Exit,
    },
];

pub fn run() -> Result<()> {
    loop {
        ui::clear_screen();
        ui::banner();
        ui::separator();

        for (index, item) in MAIN_MENU.iter().enumerate() {
            ui::menu_item(index + 1, item.label, item.description);
        }

        ui::separator();
        let choice = input::read_menu_choice(MAIN_MENU.len())?;

        match MAIN_MENU[choice - 1].action {
            MenuAction::CreateIran => placeholder(
                "CREATE IRAN",
                "This workflow will be implemented from the owner's specification.",
            )?,
            MenuAction::CreateKharej => placeholder(
                "CREATE KHAREJ",
                "This workflow will be implemented from the owner's specification.",
            )?,
            MenuAction::ManageTunnels => placeholder(
                "MANAGE TUNNELS",
                "Tunnel inventory and systemd controls are not implemented yet.",
            )?,
            MenuAction::Update => placeholder(
                "UPDATE",
                "GitHub release selection and safe binary replacement are not implemented yet.",
            )?,
            MenuAction::Exit => {
                ui::success("Goodbye!");
                break;
            }
        }
    }

    Ok(())
}

fn placeholder(title: &str, message: &str) -> Result<()> {
    ui::clear_screen();
    ui::banner();
    ui::separator();
    println!();
    ui::heading(title);
    println!();
    ui::info(message);
    println!();
    input::wait_for_enter()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn main_menu_has_expected_five_entries() {
        assert_eq!(MAIN_MENU.len(), 5);
        assert_eq!(MAIN_MENU[0].action, MenuAction::CreateIran);
        assert_eq!(MAIN_MENU[1].action, MenuAction::CreateKharej);
        assert_eq!(MAIN_MENU[2].action, MenuAction::ManageTunnels);
        assert_eq!(MAIN_MENU[3].action, MenuAction::Update);
        assert_eq!(MAIN_MENU[4].action, MenuAction::Exit);
    }

    #[test]
    fn exit_is_last_menu_entry() {
        assert_eq!(MAIN_MENU.last().unwrap().action, MenuAction::Exit);
    }
}
