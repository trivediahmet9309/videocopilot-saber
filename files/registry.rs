//! Windows registry read helpers for Videocopilot Saber.

pub const APP_KEY: &str = "Software\\Videocopilot\\Videocopilot Saber";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Videocopilot Saber";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Videocopilot Saber") },
        RegValue { name: "Version",     value: String::from("v1.5.3") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Videocopilot Saber") },
        RegValue { name: "Publisher",       value: String::from("Videocopilot") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Videocopilot Saber\\uninstall.exe\"") },
    ]
}
