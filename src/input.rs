use anyhow::{bail, Context, Result};
use std::io::{self, Write};

pub fn read_menu_choice(max: usize) -> Result<usize> {
    loop {
        print!("\nEnter your choice [1-{max}]: ");
        io::stdout()
            .flush()
            .context("failed to flush terminal output")?;

        let mut line = String::new();
        let bytes = io::stdin()
            .read_line(&mut line)
            .context("failed to read terminal input")?;

        if bytes == 0 {
            bail!("input stream closed");
        }

        match line.trim().parse::<usize>() {
            Ok(choice) if (1..=max).contains(&choice) => return Ok(choice),
            _ => ui_error(&format!(
                "Invalid choice. Enter a number between 1 and {max}."
            )),
        }
    }
}

pub fn wait_for_enter() -> Result<()> {
    print!("Press Enter to return to the main menu...");
    io::stdout()
        .flush()
        .context("failed to flush terminal output")?;

    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .context("failed to read terminal input")?;

    Ok(())
}

fn ui_error(message: &str) {
    if std::env::var_os("NO_COLOR").is_none() {
        println!("\x1b[31m[-]\x1b[0m {message}");
    } else {
        println!("[-] {message}");
    }
}
