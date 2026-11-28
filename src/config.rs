use std::path::PathBuf;

pub const INSTALL_DIR: &str = "/opt/backhaul-manager";
pub const BIN_DIR: &str = "/opt/backhaul-manager/bin";
pub const BINARY_PATH: &str = "/opt/backhaul-manager/bin/backhaul";
pub const CONFIG_DIR: &str = "/opt/backhaul-manager/configs";
pub const SYSTEMD_DIR: &str = "/etc/systemd/system";
pub const VERSION_PATH: &str = "/opt/backhaul-manager/version";

pub fn installed_version() -> String {
    std::fs::read_to_string(PathBuf::from(VERSION_PATH))
        .map(|value| value.trim().to_owned())
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "not installed".to_owned())
}
