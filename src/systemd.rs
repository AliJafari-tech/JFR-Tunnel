use anyhow::{bail, Context, Result};
use std::process::{Command, Output};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitStatus {
    pub load: String,
    pub active: String,
    pub enabled: String,
}

#[derive(Debug, Clone, Copy)]
pub enum ServiceAction {
    Start,
    Stop,
    Restart,
    Enable,
    Disable,
}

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

pub fn disable_and_stop_checked(unit: &str) -> Result<()> {
    run_systemctl(&["disable", "--now", unit])
}

pub fn reload() -> Result<()> {
    run_systemctl(&["daemon-reload"])
}

pub fn unit_status(unit: &str) -> Result<UnitStatus> {
    Ok(UnitStatus {
        load: output_value(&["show", "--property=LoadState", "--value", unit])?,
        active: output_value(&["show", "--property=ActiveState", "--value", unit])?,
        enabled: match run_output(&["is-enabled", unit]) {
            Ok(output) if output.status.success() => trim_output(output),
            Ok(output) => {
                let value = trim_output(output);
                if value.is_empty() {
                    "disabled".to_owned()
                } else {
                    value
                }
            }
            Err(_) => "unknown".to_owned(),
        },
    })
}

pub fn operate(unit: &str, action: ServiceAction) -> Result<()> {
    let verb = match action {
        ServiceAction::Start => "start",
        ServiceAction::Stop => "stop",
        ServiceAction::Restart => "restart",
        ServiceAction::Enable => "enable",
        ServiceAction::Disable => "disable",
    };
    run_systemctl(&[verb, unit])
}

pub fn show_logs(unit: &str) -> Result<()> {
    let status = Command::new("journalctl")
        .args(["--unit", unit, "--lines", "50", "--no-pager"])
        .status()
        .context("Could not run journalctl")?;
    if !status.success() {
        bail!("journalctl failed with {status}");
    }
    Ok(())
}

fn run_systemctl(args: &[&str]) -> Result<()> {
    let output = run_output(args)?;
    if !output.status.success() {
        bail!(
            "systemctl {} failed: {}",
            args.join(" "),
            trim_output(output)
        );
    }
    Ok(())
}

fn output_value(args: &[&str]) -> Result<String> {
    let output = run_output(args)?;
    if !output.status.success() {
        bail!(
            "systemctl {} failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(trim_output(output))
}

fn run_output(args: &[&str]) -> Result<Output> {
    Command::new("systemctl")
        .args(args)
        .output()
        .with_context(|| format!("Could not run systemctl {}", args.join(" ")))
}

fn trim_output(output: Output) -> String {
    String::from_utf8_lossy(&output.stdout).trim().to_owned()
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
