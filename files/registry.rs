//! Windows registry read helpers for Raycast Ai.

pub const APP_KEY: &str = "Software\\Raycast\\Raycast Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Raycast Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Raycast Ai") },
        RegValue { name: "Version",     value: String::from("v1.5.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Raycast Ai") },
        RegValue { name: "Publisher",       value: String::from("Raycast") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Raycast Ai\\uninstall.exe\"") },
    ]
}
