use std::path::PathBuf;

pub const INSTALL_DIR: &str = "/opt/backhaul-manager";
pub const BINARY_PATH: &str = "/opt/backhaul-manager/bin/backhaul";
pub const CONFIG_DIR: &str = "/opt/backhaul-manager/configs";
pub const SYSTEMD_DIR: &str = "/etc/systemd/system";

pub fn installed_version() -> String {
    let path = PathBuf::from(INSTALL_DIR).join("version");
    std::fs::read_to_string(path)
        .map(|value| value.trim().to_owned())
        .ok()
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "not installed".to_owned())
}
