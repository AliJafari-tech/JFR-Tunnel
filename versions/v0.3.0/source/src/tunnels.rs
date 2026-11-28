use anyhow::{Context, Result};
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TunnelRole {
    Server,
    Client,
}

#[derive(Debug, Clone)]
pub struct Tunnel {
    pub name: String,
    pub role: TunnelRole,
    pub config_path: PathBuf,
    pub service_name: String,
}

impl Tunnel {
    pub fn new(name: String, role: TunnelRole) -> anyhow::Result<Self> {
        let service_name = crate::systemd::service_name(&name)?;
        let config_path = PathBuf::from(crate::config::CONFIG_DIR).join(format!("{name}.toml"));

        Ok(Self {
            name,
            role,
            config_path,
            service_name,
        })
    }
}

pub fn discover() -> Result<Vec<Tunnel>> {
    let directory = PathBuf::from(crate::config::CONFIG_DIR);
    let entries = match fs::read_dir(&directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(error).with_context(|| format!("Could not read {}", directory.display()))
        }
    };

    let mut tunnels = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if !entry.file_type()?.is_file() || path.extension().is_none_or(|ext| ext != "toml") {
            continue;
        }
        let Some(name) = path.file_stem().and_then(|value| value.to_str()) else {
            continue;
        };
        if crate::systemd::service_name(name).is_err() {
            continue;
        }
        let contents = fs::read_to_string(&path)
            .with_context(|| format!("Could not read tunnel config {}", path.display()))?;
        let Some(role) = role_from_config(&contents) else {
            continue;
        };
        tunnels.push(Tunnel::new(name.to_owned(), role)?);
    }
    tunnels.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(tunnels)
}

fn role_from_config(contents: &str) -> Option<TunnelRole> {
    let has_server = contents.lines().any(|line| line.trim() == "[server]");
    let has_client = contents.lines().any(|line| line.trim() == "[client]");
    match (has_server, has_client) {
        (true, false) => Some(TunnelRole::Server),
        (false, true) => Some(TunnelRole::Client),
        _ => None,
    }
}

impl TunnelRole {
    pub fn label(self) -> &'static str {
        match self {
            Self::Server => "Server",
            Self::Client => "Client",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{role_from_config, TunnelRole};

    #[test]
    fn detects_single_backhaul_role_and_rejects_ambiguous_config() {
        assert_eq!(
            role_from_config("[server]\nbind_addr = '0.0.0.0:1'"),
            Some(TunnelRole::Server)
        );
        assert_eq!(
            role_from_config("[client]\nremote_addr = 'host:1'"),
            Some(TunnelRole::Client)
        );
        assert_eq!(role_from_config("[server]\n[client]"), None);
        assert_eq!(role_from_config("transport = 'tcp'"), None);
    }
}
