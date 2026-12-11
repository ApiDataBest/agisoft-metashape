//! Windows registry read helpers for Agisoft Metashape.

pub const APP_KEY: &str = "Software\\Agisoft\\Agisoft Metashape";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Agisoft Metashape";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Agisoft Metashape") },
        RegValue { name: "Version",     value: String::from("v1.8.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Agisoft Metashape") },
        RegValue { name: "Publisher",       value: String::from("Agisoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Agisoft Metashape\\uninstall.exe\"") },
    ]
}
