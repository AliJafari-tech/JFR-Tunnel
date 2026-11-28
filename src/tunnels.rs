use std::path::PathBuf;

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
        let config_path = PathBuf::from(crate::config::CONFIG_DIR)
            .join(format!("{name}.toml"));

        Ok(Self {
            name,
            role,
            config_path,
            service_name,
        })
    }
}
