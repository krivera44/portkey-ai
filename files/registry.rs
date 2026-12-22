//! Windows registry read helpers for Portkey Ai.

pub const APP_KEY: &str = "Software\\Portkey\\Portkey Ai";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Portkey Ai";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Portkey Ai") },
        RegValue { name: "Version",     value: String::from("v3.6.16") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Portkey Ai") },
        RegValue { name: "Publisher",       value: String::from("Portkey") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Portkey Ai\\uninstall.exe\"") },
    ]
}
