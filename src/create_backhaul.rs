use anyhow::{Context, Result};
use std::{
    fs::{self, File},
    io::{Read, Write},
    net::IpAddr,
    os::unix::fs::PermissionsExt,
    path::Path,
};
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
        "CREATE {} / JAFAR TUNNEL CORE / {}",
        side.label(),
        crate::tunnel_menu::transport_name(transport).to_uppercase()
    ));

    if !system::is_root() {
        ui::error("Creating a system service requires root permissions.");
        ui::info("Exit Jafar Tunnel and run it with sudo, then retry.");
        ui::wait_for_enter()?;
        return Ok(());
    }
    if !Path::new(config::BINARY_PATH).is_file() {
        ui::error("The shared tunnel core is not installed.");
        ui::info("Use Update to install the tunnel core before creating a tunnel.");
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

    let Some(address) = prompt_address(role, crate::tunnel_menu::transport_name(transport))? else {
        return Ok(());
    };

    let Some(token_input) = ui::prompt_line("Shared authentication token (Enter to generate): ")?
    else {
        return Ok(());
    };
    let token = if token_input.is_empty() {
        let token = generate_token()?;
        ui::info(&format!(
            "Generated shared token (copy this to the peer): {token}"
        ));
        token
    } else {
        token_input
    };

    let Some(preset) = prompt_preset()? else {
        return Ok(());
    };
    let mut ports = Vec::new();
    if role == "server" {
        ui::info("Port forwarding is optional; leave blank to configure it later.");
        let Some(input) = ui::prompt_line("Forwarding rules (optional, e.g. 443 or 4000=5000): ")?
        else {
            return Ok(());
        };
        ports = input
            .split(',')
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_owned)
            .collect();
        if ports.iter().any(|v| !valid_port_rule(v)) {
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
        preset,
    );
    println!();
    ui::info(&format!(
        "Role: {role}; transport: {}; preset: {}",
        crate::tunnel_menu::transport_name(transport),
        preset.name()
    ));
    ui::info(&format!("Endpoint: {address}"));
    if role == "server" && ports.is_empty() {
        ui::info("Forwarding rules: none (can be configured later)");
    }
    ui::info(&format!("Config: {}", config_path.display()));
    ui::info(&format!("Service: {unit_name}"));
    let Some(confirm) =
        ui::prompt_line("Create config and enable/start this service now? [Y/n]: ")?
    else {
        return Ok(());
    };
    if !confirm.is_empty() && !matches!(confirm.as_str(), "y" | "Y" | "yes" | "YES" | "Yes") {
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

fn prompt_address(role: &str, transport: &str) -> Result<Option<String>> {
    if role != "server" {
        loop {
            let Some(address) = ui::prompt_line("Iran server address (host:port): ")? else {
                return Ok(None);
            };
            if let Some(address) = normalize_host_port(&address) {
                return Ok(Some(address));
            }
            ui::error("Enter a host or IP address and a port from 1 to 65535.");
        }
    }

    ui::draw_section("LISTEN ADDRESS");
    ui::menu_item(1, "All interfaces", "IPv4 + IPv6 wildcard ([::])");
    ui::menu_item(2, "Specific address", "bind to one IP or hostname");
    let Some(choice) = ui::prompt_choice(2)? else {
        return Ok(None);
    };
    let host = if choice == 1 {
        "::".to_owned()
    } else {
        let Some(host) = prompt_required("Listen host or IP address: ")? else {
            return Ok(None);
        };
        if !valid_host(&host) {
            ui::error("Enter a valid IPv4, IPv6, or hostname.");
            ui::wait_for_enter()?;
            return Ok(None);
        }
        host.trim_matches(['[', ']']).to_owned()
    };

    loop {
        let Some(port) = ui::prompt_line("Listen port (1-65535): ")? else {
            return Ok(None);
        };
        if !valid_port(&port) {
            ui::error("Enter a port from 1 to 65535.");
            continue;
        }
        let port_number = port.parse::<u16>()?;
        if server_port_in_use(port_number, transport)? {
            ui::error(&format!(
                "Port {port} is already used by a local listener or managed tunnel."
            ));
            continue;
        }
        let host = if host.contains(':') {
            format!("[{host}]")
        } else {
            host
        };
        return Ok(Some(format!("{host}:{port}")));
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Preset {
    Eco,
    Fast,
    Aggressive,
    UltraSpeed,
}

impl Preset {
    fn values(self) -> (u16, bool, u16, u16, u16, u16, bool) {
        match self {
            Self::Eco => (2, false, 75, 4, 3, 40, false),
            Self::Fast => (8, false, 45, 8, 3, 30, true),
            Self::Aggressive => (16, true, 30, 16, 2, 20, true),
            Self::UltraSpeed => (32, true, 20, 32, 1, 10, true),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Eco => "eco",
            Self::Fast => "fast",
            Self::Aggressive => "aggressive",
            Self::UltraSpeed => "ultraspeed",
        }
    }
}

fn prompt_preset() -> Result<Option<Preset>> {
    ui::draw_section("PERFORMANCE PRESET");
    ui::menu_item(1, "eco", "lower connection pool and resource use");
    ui::menu_item(2, "fast", "balanced latency and throughput");
    ui::menu_item(3, "aggressive", "higher pool and faster reconnects");
    ui::menu_item(
        4,
        "ultraspeed",
        "highest pool; uses more memory and sockets",
    );
    Ok(match ui::prompt_choice(4)? {
        Some(1) => Some(Preset::Eco),
        Some(2) => Some(Preset::Fast),
        Some(3) => Some(Preset::Aggressive),
        Some(4) => Some(Preset::UltraSpeed),
        _ => None,
    })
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

fn normalize_host_port(value: &str) -> Option<String> {
    let Some((host, port)) = value.rsplit_once(':') else {
        return None;
    };
    let host = host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
        .unwrap_or(host);
    if !valid_host(host) || !valid_port(port) {
        return None;
    }
    let host = if host.contains(':') {
        format!("[{host}]")
    } else {
        host.to_owned()
    };
    Some(format!("{host}:{port}"))
}

fn valid_host(host: &str) -> bool {
    if host.is_empty() {
        return false;
    }
    if host.parse::<IpAddr>().is_ok() {
        return true;
    }
    host.len() <= 253
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
                && label.as_bytes()[0].is_ascii_alphanumeric()
                && label.as_bytes()[label.len() - 1].is_ascii_alphanumeric()
        })
}

fn valid_port(port: &str) -> bool {
    port.parse::<u16>().is_ok_and(|port| port > 0)
}

fn server_port_in_use(port: u16, transport: &str) -> Result<bool> {
    let config_dir = Path::new(config::CONFIG_DIR);
    let entries = match fs::read_dir(config_dir) {
        Ok(entries) => Some(entries),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => return Err(error).context("Could not inspect managed tunnel configs"),
    };
    if let Some(entries) = entries {
        for entry in entries {
            let entry = entry?;
            let path = entry.path();
            if !entry.file_type()?.is_file()
                || path.extension().is_none_or(|extension| extension != "toml")
            {
                continue;
            }
            let contents = fs::read_to_string(&path)
                .with_context(|| format!("Could not inspect tunnel config {}", path.display()))?;
            let Ok(value) = contents.parse::<toml::Value>() else {
                continue;
            };
            let Some(server) = value.get("server") else {
                continue;
            };
            let same_protocol = server
                .get("transport")
                .and_then(toml::Value::as_str)
                .is_some_and(|existing| (existing == "udp") == (transport == "udp"));
            let same_port = server
                .get("bind_addr")
                .and_then(toml::Value::as_str)
                .and_then(address_port)
                == Some(port);
            if same_protocol && same_port {
                return Ok(true);
            }
        }
    }

    let files = if transport == "udp" {
        ["/proc/net/udp", "/proc/net/udp6"]
    } else {
        ["/proc/net/tcp", "/proc/net/tcp6"]
    };
    for path in files {
        match fs::read_to_string(path) {
            Ok(contents) if proc_table_uses_port(&contents, port, transport == "udp") => {
                return Ok(true)
            }
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error).context(format!("Could not inspect {path}")),
        }
    }
    Ok(false)
}

fn address_port(address: &str) -> Option<u16> {
    let (_, port) = address.rsplit_once(':')?;
    port.parse().ok()
}

fn proc_table_uses_port(contents: &str, port: u16, udp: bool) -> bool {
    contents.lines().skip(1).any(|line| {
        let mut fields = line.split_whitespace();
        let (Some(_), Some(local_address), Some(_), Some(state)) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return false;
        };
        let Some((_, hex_port)) = local_address.rsplit_once(':') else {
            return false;
        };
        u16::from_str_radix(hex_port, 16) == Ok(port) && (udp || state == "0A")
    })
}

fn generate_token() -> Result<String> {
    let mut bytes = [0_u8; 32];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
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
    preset: Preset,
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
    let (pool, aggressive, keepalive, mux_con, retry, heartbeat, nodelay) = preset.values();
    if role == "server" {
        let heartbeat = if transport == "udp" {
            heartbeat.min(20)
        } else {
            heartbeat
        };
        out.push_str(&format!("heartbeat = {heartbeat}\n"));
        out.push_str("channel_size = 2048\n");
        if transport != "udp" {
            out.push_str(&format!(
                "keepalive_period = {keepalive}\nnodelay = {nodelay}\n"
            ));
        }
        if matches!(transport, "tcpmux" | "wsmux" | "wssmux") {
            out.push_str(&format!("mux_con = {mux_con}\n"));
        }
        if !ports.is_empty() {
            out.push_str("ports = [\n");
            for port in ports {
                out.push_str(&format!("  {},\n", quote(port)));
            }
            out.push_str("]\n");
        }
        if let Some((cert, key)) = tls {
            out.push_str(&format!(
                "tls_cert = {}\ntls_key = {}\n",
                quote(cert),
                quote(key)
            ));
        }
    } else {
        out.push_str(&format!(
            "connection_pool = {pool}\naggressive_pool = {aggressive}\nretry_interval = {retry}\n"
        ));
        if transport != "udp" {
            out.push_str(&format!(
                "keepalive_period = {keepalive}\nnodelay = {nodelay}\ndial_timeout = 10\n"
            ));
        }
    }
    out.push_str(&format!("# preset = {}\n", preset.name()));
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
    use super::{normalize_host_port, quote, render_config, valid_port_rule, Preset};

    #[test]
    fn server_config_uses_documented_fields_and_escapes_strings() {
        let text = render_config(
            "server",
            "0.0.0.0:3080",
            "tcp",
            "a\"b",
            &["443".into()],
            None,
            Preset::Fast,
        );
        assert!(text.contains("[server]"));
        assert!(text.contains("token = \"a\\\"b\""));
        assert!(text.contains("ports = [\n  \"443\",\n]"));
    }

    #[test]
    fn validates_address_and_documented_forwarding_syntax() {
        assert_eq!(
            normalize_host_port("example.com:3080").as_deref(),
            Some("example.com:3080")
        );
        assert_eq!(normalize_host_port("host:0"), None);
        assert_eq!(
            normalize_host_port("[2001:db8::1]:3080").as_deref(),
            Some("[2001:db8::1]:3080")
        );
        assert_eq!(
            normalize_host_port("2001:db8::1:3080").as_deref(),
            Some("[2001:db8::1]:3080")
        );
        assert!(valid_port_rule("443-600=1.1.1.1:5201"));
        assert!(!valid_port_rule("443; reboot"));
        assert_eq!(quote("x\\y"), "\"x\\\\y\"");
    }

    #[test]
    fn presets_generate_role_and_transport_specific_tuning_without_required_ports() {
        let server = render_config(
            "server",
            "[::]:3080",
            "tcpmux",
            "token",
            &[],
            None,
            Preset::Eco,
        );
        assert!(server.contains("bind_addr = \"[::]:3080\""));
        assert!(server.contains("mux_con = 4"));
        assert!(!server.contains("ports = ["));
        assert!(server.contains("nodelay = false"));
        assert!(server.parse::<toml::Value>().is_ok());

        let client = render_config(
            "client",
            "iran:3080",
            "tcp",
            "token",
            &[],
            None,
            Preset::UltraSpeed,
        );
        assert!(client.contains("connection_pool = 32"));
        assert!(client.contains("aggressive_pool = true"));
        assert!(client.contains("retry_interval = 1"));
        assert!(client.contains("nodelay = true"));
        assert!(client.parse::<toml::Value>().is_ok());
    }

    #[test]
    fn checks_listening_tcp_and_bound_udp_ports_from_proc_tables() {
        let tcp = "sl local_address rem_address st\n  0: 00000000:0F1E 00000000:0000 0A\n";
        let tcp_connection =
            "sl local_address rem_address st\n  0: 00000000:0F1E 00000000:0000 01\n";
        let udp = "sl local_address rem_address st\n  0: 00000000:0F1E 00000000:0000 07\n";
        assert!(super::proc_table_uses_port(tcp, 3870, false));
        assert!(!super::proc_table_uses_port(tcp_connection, 3870, false));
        assert!(super::proc_table_uses_port(udp, 3870, true));
        assert_eq!(super::address_port("[::]:3870"), Some(3870));
    }
}
