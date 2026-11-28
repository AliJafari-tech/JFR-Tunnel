use std::io::{self, IsTerminal, Write};

const RED: &str = "\x1b[31m";
const WHITE_BOLD: &str = "\x1b[1;37m";
const GRAY: &str = "\x1b[90m";
const GREEN: &str = "\x1b[32m";
const RESET: &str = "\x1b[0m";

fn color_enabled() -> bool {
    std::env::var_os("NO_COLOR").is_none() && io::stdout().is_terminal()
}

fn paint(code: &str, text: &str) -> String {
    if color_enabled() {
        format!("{code}{text}{RESET}")
    } else {
        text.to_owned()
    }
}

pub fn clear_screen() {
    if color_enabled() {
        print!("\x1b[2J\x1b[H");
        let _ = io::stdout().flush();
    }
}

pub fn banner() {
    let logo = r#"
 ____             _    __          __
| __ )  __ _  ___| | __\ \        / /_
|  _ \ / _` |/ __| |/ / \ \  /\  / / _ \
| |_) | (_| | (__|   <   \ \/  \/ / (_) |
|____/ \__,_|\___|_|\_\   \__/\__/ \___/
"#;
    println!("{}", paint(RED, logo));
    println!("{}", paint(GRAY, "Backhaul GUI — Linux tunnel manager"));
    println!(
        "{}",
        paint(GRAY, "One binary · Multiple TOML configurations · systemd")
    );
    println!();
}

pub fn separator() {
    println!(
        "{}",
        paint(
            GRAY,
            "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
        )
    );
    println!();
}

pub fn menu_item(number: usize, label: &str, description: &str) {
    let number = paint(RED, &format!("{number:>2})"));
    let label_width = 24usize;
    let padded_label = format!("{label:<label_width$}");
    let label = paint(WHITE_BOLD, &padded_label);
    let description = paint(GRAY, description);
    println!(" {number} {label}  {description}");
}

pub fn heading(text: &str) {
    println!("{}", paint(WHITE_BOLD, text));
}

pub fn info(text: &str) {
    println!("{}", paint(GRAY, &format!("[*] {text}")));
}

pub fn success(text: &str) {
    println!("{}", paint(GREEN, &format!("[+] {text}")));
}
