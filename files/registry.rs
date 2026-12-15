//! Windows registry read helpers for Quixel Megascans.

pub const APP_KEY: &str = "Software\\Quixel\\Quixel Megascans";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Quixel Megascans";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Quixel Megascans") },
        RegValue { name: "Version",     value: String::from("v4.9.2") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Quixel Megascans") },
        RegValue { name: "Publisher",       value: String::from("Quixel") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Quixel Megascans\\uninstall.exe\"") },
    ]
}
