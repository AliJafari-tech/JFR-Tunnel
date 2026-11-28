use anyhow::{Context, Result};
use std::{io::Write, os::unix::fs::PermissionsExt, path::Path};
use tempfile::NamedTempFile;

use crate::{
    config, system, systemd,
    tunnel_menu::{BackhaulTransport, TunnelSide},
    ui,
};

pub fn run(side: TunnelSide, transport: BackhaulTransport) -> Result<()> {
    ui::clear_screen();
    ui::draw_header();
    ui::draw_section(&format!(
        "CREATE {} / BACKHAUL / {}",
        side.label(),
        crate::tunnel_menu::transport_name(transport).to_uppercase()
    ));

    if !system::is_root() {
        ui::error("Creating a system service requires root permissions.");
        ui::info("Exit Backhaul GUI and run it with sudo, then retry.");
        ui::wait_for_enter()?;
        return Ok(());
    }
    if !Path::new(config::BINARY_PATH).is_file() {
        ui::error("The shared Backhaul binary is not installed.");
        ui::info("Use Update to install Backhaul before creating a tunnel.");
        ui::wait_for_enter()?;
        return Ok(());
    }

    let role = match side {
        TunnelSide::Iran => "server",
        TunnelSide::Kharej => "client",
    };
    let Some(name) = prompt_required("Tunnel name (lowercase letters, digits, hyphens): ")? else {
        return Ok(());
    };
    if systemd::service_name(&name).is_err() {
        ui::error(
            "Name must use lowercase letters, digits, and single hyphens, up to 48 characters.",
        );
        ui::wait_for_enter()?;
        return Ok(());
    }

    let address_prompt = if role == "server" {
        "Listen address (host:port, e.g. 0.0.0.0:3080): "
    } else {
        "Iran server address (host:port): "
    };
    let Some(address) = prompt_required(address_prompt)? else {
        return Ok(());
    };
    if !valid_host_port(&address) {
        ui::error("Enter an address with a host and a port from 1 to 65535.");
        ui::wait_for_enter()?;
        return Ok(());
    }

    let Some(token) = prompt_required("Shared authentication token: ")? else {
        return Ok(());
    };
    let mut ports = Vec::new();
    if role == "server" {
        ui::info("Enter Backhaul forwarding rules separated by commas, using its documented ports syntax.");
        let Some(input) = prompt_required("Forwarding rules (for example 443 or 4000=5000): ")?
        else {
            return Ok(());
        };
        ports = input
            .split(',')
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
            .collect();
        if ports.is_empty() || ports.iter().any(|v| !valid_port_rule(v)) {
            ui::error(
                "Forwarding rules may contain only digits, IP/address characters, and : - = . [ ]",
            );
            ui::wait_for_enter()?;
            return Ok(());
        }
    }

    let mut tls_paths = None;
    if role == "server"
        && matches!(
            transport,
            BackhaulTransport::Wss | BackhaulTransport::WssMux
        )
    {
        let Some(cert) = prompt_required("TLS certificate path on this server: ")? else {
            return Ok(());
        };
        let Some(key) = prompt_required("TLS private key path on this server: ")? else {
            return Ok(());
        };
        if !Path::new(&cert).is_file() || !Path::new(&key).is_file() {
            ui::error("The TLS certificate and key must already exist on this server.");
            ui::wait_for_enter()?;
            return Ok(());
        }
        tls_paths = Some((cert, key));
    }

    let config_path = Path::new(config::CONFIG_DIR).join(format!("{name}.toml"));
    let unit_name = systemd::service_name(&name)?;
    let unit_path = Path::new(config::SYSTEMD_DIR).join(&unit_name);
    if config_path.exists() || unit_path.exists() {
        ui::error("A config or service with that name already exists; existing files were left unchanged.");
        ui::wait_for_enter()?;
        return Ok(());
    }

    let toml = render_config(
        role,
        &address,
        crate::tunnel_menu::transport_name(transport),
        &token,
        &ports,
        tls_paths.as_ref(),
    );
    println!();
    ui::info(&format!(
        "Role: {role}; transport: {}",
        crate::tunnel_menu::transport_name(transport)
    ));
    ui::info(&format!("Config: {}", config_path.display()));
    ui::info(&format!("Service: {unit_name}"));
    let Some(confirm) =
        ui::prompt_line("Create config and enable/start this service now? [y/N]: ")?
    else {
        return Ok(());
    };
    if !matches!(confirm.as_str(), "y" | "Y" | "yes" | "YES" | "Yes") {
        ui::warning("Tunnel creation cancelled; no files were written.");
        ui::wait_for_enter()?;
        return Ok(());
    }

    std::fs::create_dir_all(config::CONFIG_DIR)
        .context("Could not create the tunnel config directory")?;
    std::fs::create_dir_all(config::SYSTEMD_DIR)
        .context("Could not access the systemd unit directory")?;
    write_new(&config_path, toml.as_bytes(), 0o600)?;
    let unit = systemd::unit_contents(&name, config_path.to_str().context("Invalid config path")?)?;
    if let Err(error) = write_new(&unit_path, unit.as_bytes(), 0o644) {
        let _ = std::fs::remove_file(&config_path);
        ui::error(&format!("Could not install the service unit: {error:#}"));
        ui::wait_for_enter()?;
        return Ok(());
    }
    if let Err(error) = systemd::enable_and_start(&unit_name) {
        systemd::disable_and_stop(&unit_name);
        let _ = std::fs::remove_file(&unit_path);
        let _ = std::fs::remove_file(&config_path);
        ui::error(&format!("Could not activate the tunnel service: {error:#}"));
        ui::info("The newly created service, config, and unit were rolled back.");
        ui::wait_for_enter()?;
        return Ok(());
    }
    ui::success(&format!(
        "Tunnel {name} was created and {unit_name} was enabled and started."
    ));
    ui::info(&format!("Config: {}", config_path.display()));
    ui::wait_for_enter()?;
    Ok(())
}

fn prompt_required(prompt: &str) -> Result<Option<String>> {
    loop {
        let Some(value) = ui::prompt_line(prompt)? else {
            return Ok(None);
        };
        if !value.is_empty() {
            return Ok(Some(value));
        }
        ui::error("This value is required.");
    }
}

fn valid_host_port(value: &str) -> bool {
    let Some((host, port)) = value.rsplit_once(':') else {
        return false;
    };
    !host.is_empty() && port.parse::<u16>().is_ok_and(|port| port > 0)
}

fn valid_port_rule(value: &str) -> bool {
    value
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b".:=[]-".contains(&b))
        && value.bytes().any(|b| b.is_ascii_digit())
}

fn render_config(
    role: &str,
    address: &str,
    transport: &str,
    token: &str,
    ports: &[String],
    tls: Option<&(String, String)>,
) -> String {
    let mut out = String::new();
    out.push_str(&format!("[{role}]\n"));
    out.push_str(&format!(
        "{} = {}\n",
        if role == "server" {
            "bind_addr"
        } else {
            "remote_addr"
        },
        quote(address)
    ));
    out.push_str(&format!("transport = {}\n", quote(transport)));
    out.push_str(&format!("token = {}\n", quote(token)));
    if role == "server" {
        out.push_str("ports = [\n");
        for port in ports {
            out.push_str(&format!("  {},\n", quote(port)));
        }
        out.push_str("]\n");
        if let Some((cert, key)) = tls {
            out.push_str(&format!(
                "tls_cert = {}\ntls_key = {}\n",
                quote(cert),
                quote(key)
            ));
        }
    }
    out
}

fn quote(value: &str) -> String {
    format!(
        "\"{}\"",
        value
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
    )
}

fn write_new(path: &Path, contents: &[u8], mode: u32) -> Result<()> {
    let parent = path
        .parent()
        .context("Destination has no parent directory")?;
    let mut staged = NamedTempFile::new_in(parent)?;
    staged.write_all(contents)?;
    staged
        .as_file()
        .set_permissions(std::fs::Permissions::from_mode(mode))?;
    staged.as_file().sync_all()?;
    staged
        .persist_noclobber(path)
        .map_err(|error| error.error)
        .with_context(|| format!("Could not install {}", path.display()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{quote, render_config, valid_host_port, valid_port_rule};

    #[test]
    fn server_config_uses_documented_fields_and_escapes_strings() {
        let text = render_config(
            "server",
            "0.0.0.0:3080",
            "tcp",
            "a\"b",
            &["443".into()],
            None,
        );
        assert!(text.contains("[server]"));
        assert!(text.contains("token = \"a\\\"b\""));
        assert!(text.contains("ports = [\n  \"443\",\n]"));
    }

    #[test]
    fn validates_address_and_documented_forwarding_syntax() {
        assert!(valid_host_port("example.com:3080"));
        assert!(!valid_host_port("host:0"));
        assert!(valid_port_rule("443-600=1.1.1.1:5201"));
        assert!(!valid_port_rule("443; reboot"));
        assert_eq!(quote("x\\y"), "\"x\\\\y\"");
    }
}
