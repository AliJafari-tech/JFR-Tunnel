use anyhow::Result;
use std::io::{self, IsTerminal, Write};

use crate::{config, menu::MenuItem, system};

const RED: &str = "\x1b[31m";
const WHITE_BOLD: &str = "\x1b[1;37m";
const GRAY: &str = "\x1b[90m";
const GREEN: &str = "\x1b[32m";
const YELLOW: &str = "\x1b[33m";
const RESET: &str = "\x1b[0m";
const RULE_WIDTH: usize = 64;

fn terminal_enabled() -> bool {
    io::stdout().is_terminal()
}

fn color_enabled() -> bool {
    terminal_enabled() && std::env::var_os("NO_COLOR").is_none()
}

fn paint(text: &str, color: &str) -> String {
    if color_enabled() {
        format!("{color}{text}{RESET}")
    } else {
        text.to_owned()
    }
}

pub fn clear_screen() {
    // Stay on the normal terminal screen to preserve natural selection/copy.
    if terminal_enabled() {
        print!("\x1b[2J\x1b[H");
        let _ = io::stdout().flush();
    }
}

pub fn draw_header() {
    let logo = [
        " ____             _    _           _           ",
        "| __ )  __ _  ___| | _| |__   __ _| |_   _ ___",
        "|  _ \\ / _` |/ __| |/ / '_ \\ / _` | | | | / __|",
        "| |_) | (_| | (__|   <| | | | (_| | | |_| \\__ \\",
        "|____/ \\__,_|\\___|_|\\_\\_| |_|\\__,_|_|\\__,_|___/",
    ];

    for line in logo {
        println!("{}", paint(line, RED));
    }

    println!(
        "{}",
        paint(
            "Backhaul GUI — Linux tunnel manager, one shared binary and multiple TOML tunnels",
            GRAY
        )
    );
    println!(
        "{}",
        paint("GitHub: https://github.com/Musixal/Backhaul", GRAY)
    );
    println!();

    draw_rule();
    println!();

    let binary_state = if std::path::Path::new(config::BINARY_PATH).is_file() {
        paint("installed", GREEN)
    } else {
        paint("not installed", YELLOW)
    };

    print!("{}", paint("Platform: ", GRAY));
    print!(
        "{}",
        paint(&format!("Linux/{}", system::architecture()), WHITE_BOLD)
    );
    print!("{}", paint(", Backhaul binary: ", GRAY));
    println!("{binary_state}");

    print!("{}", paint("Installed Backhaul version: ", GRAY));
    println!("{}", paint(&config::installed_version(), WHITE_BOLD));
    println!();
}

pub fn draw_main_menu(items: &[MenuItem]) {
    for (index, item) in items.iter().enumerate() {
        let number = format!("{:>2})", index + 1);
        let label = format!("{:<22}", item.label);

        println!(
            " {} {} {}",
            paint(&number, RED),
            paint(&label, WHITE_BOLD),
            paint(item.description, GRAY)
        );
    }

    println!();
    draw_rule();
    println!();
}

pub fn draw_section(title: &str) {
    println!("{}", paint(title, WHITE_BOLD));
    println!();
    draw_rule();
    println!();
}

pub fn info(message: &str) {
    println!("{}", paint(&format!("[*] {message}"), GRAY));
}

pub fn success(message: &str) {
    println!("{}", paint(&format!("[+] {message}"), GREEN));
}

pub fn warning(message: &str) {
    println!("{}", paint(&format!("[!] {message}"), YELLOW));
}

pub fn error(message: &str) {
    println!("{}", paint(&format!("[-] {message}"), RED));
}

pub fn prompt_line(prompt: &str) -> Result<Option<String>> {
    print!("{}", paint(prompt, WHITE_BOLD));
    io::stdout().flush()?;

    let mut input = String::new();
    let bytes_read = io::stdin().read_line(&mut input)?;
    if bytes_read == 0 {
        return Ok(None);
    }

    Ok(Some(input.trim().to_owned()))
}

pub fn prompt_choice(max: usize) -> Result<Option<usize>> {
    let Some(input) = prompt_line(&format!("Enter your choice [1-{max}]: "))? else {
        return Ok(None);
    };

    match input.parse::<usize>() {
        Ok(value) if (1..=max).contains(&value) => Ok(Some(value)),
        _ => {
            println!();
            error("Invalid selection. Please enter a listed number.");
            wait_for_enter()?;
            Ok(Some(0))
        }
    }
}

pub fn show_placeholder(title: &str, description: &str) -> Result<()> {
    clear_screen();
    draw_header();
    println!("{}", paint(title, WHITE_BOLD));
    println!();
    println!("{}", paint(description, GRAY));
    println!();
    warning("This workflow is reserved for the next implementation stage.");
    println!();
    draw_rule();
    wait_for_enter()
}

pub fn show_goodbye() {
    println!();
    println!("{}", paint("Backhaul GUI closed. Goodbye!", GREEN));
}

pub fn wait_for_enter() -> Result<()> {
    print!(
        "{}",
        paint("Press Enter to return to the main menu...", WHITE_BOLD)
    );
    io::stdout().flush()?;

    let mut input = String::new();
    let _ = io::stdin().read_line(&mut input)?;
    Ok(())
}

fn draw_rule() {
    println!("{}", paint(&"━".repeat(RULE_WIDTH), GRAY));
}
