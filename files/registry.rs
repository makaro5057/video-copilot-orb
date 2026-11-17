//! Windows registry read helpers for Video Copilot Orb.

pub const APP_KEY: &str = "Software\\Video\\Video Copilot Orb";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Video Copilot Orb";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Video Copilot Orb") },
        RegValue { name: "Version",     value: String::from("v1.3.29") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Video Copilot Orb") },
        RegValue { name: "Publisher",       value: String::from("Video") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Video Copilot Orb\\uninstall.exe\"") },
    ]
}
