use anyhow::{bail, Context, Result};
use std::process::Command;

/// Build a systemd unit name for a tunnel after strict name validation.
pub fn service_name(tunnel_name: &str) -> Result<String> {
    let valid = !tunnel_name.is_empty()
        && tunnel_name.len() <= 48
        && tunnel_name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !tunnel_name.starts_with('-')
        && !tunnel_name.ends_with('-')
        && !tunnel_name.contains("--");

    if !valid {
        bail!(
            "Tunnel name must use lowercase letters, digits, and single hyphens (max 48 characters)"
        );
    }

    Ok(format!("backhaul-{tunnel_name}.service"))
}

pub fn unit_contents(tunnel_name: &str, config_path: &str) -> Result<String> {
    let service = service_name(tunnel_name)?;
    let description = service.trim_end_matches(".service");
    Ok(format!(
        "[Unit]\nDescription=Backhaul Tunnel - {description}\nWants=network-online.target\nAfter=network-online.target\n\n[Service]\nType=simple\nExecStart={}/backhaul -c {config_path}\nRestart=always\nRestartSec=3\nLimitNOFILE=1048576\n\n[Install]\nWantedBy=multi-user.target\n",
        crate::config::BIN_DIR
    ))
}

pub fn enable_and_start(unit: &str) -> Result<()> {
    run_systemctl(&["daemon-reload"])?;
    run_systemctl(&["enable", "--now", unit])?;
    run_systemctl(&["is-active", "--quiet", unit])
}

pub fn disable_and_stop(unit: &str) {
    let _ = run_systemctl(&["disable", "--now", unit]);
    let _ = run_systemctl(&["daemon-reload"]);
}

fn run_systemctl(args: &[&str]) -> Result<()> {
    let status = Command::new("systemctl")
        .args(args)
        .status()
        .with_context(|| format!("Could not run systemctl {}", args.join(" ")))?;
    if !status.success() {
        bail!("systemctl {} failed with {status}", args.join(" "));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::service_name;

    #[test]
    fn builds_expected_service_name() {
        assert_eq!(
            service_name("iran-edge").unwrap(),
            "backhaul-iran-edge.service"
        );
    }

    #[test]
    fn rejects_path_and_shell_characters() {
        assert!(service_name("../iran").is_err());
        assert!(service_name("iran;reboot").is_err());
        assert!(service_name("-iran").is_err());
        assert!(service_name("iran-").is_err());
    }

    #[test]
    fn renders_unit_with_shared_binary_and_tunnel_config() {
        let unit =
            super::unit_contents("iran-edge", "/opt/backhaul-manager/configs/iran-edge.toml")
                .unwrap();
        assert!(unit.contains("ExecStart=/opt/backhaul-manager/bin/backhaul -c /opt/backhaul-manager/configs/iran-edge.toml"));
        assert!(unit.contains("Restart=always"));
    }
}
