//! Windows registry read helpers for Idrive Mini.

pub const APP_KEY: &str = "Software\\Idrive\\Idrive Mini";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Idrive Mini";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Idrive Mini") },
        RegValue { name: "Version",     value: String::from("v4.8.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Idrive Mini") },
        RegValue { name: "Publisher",       value: String::from("Idrive") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Idrive Mini\\uninstall.exe\"") },
    ]
}
