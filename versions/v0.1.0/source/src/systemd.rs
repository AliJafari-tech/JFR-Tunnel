use anyhow::{bail, Result};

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
}
