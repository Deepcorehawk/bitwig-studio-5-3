//! Windows registry read helpers for Bitwig Studio 5 3.

pub const APP_KEY: &str = "Software\\Bitwig\\Bitwig Studio 5 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Bitwig Studio 5 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Bitwig Studio 5 3") },
        RegValue { name: "Version",     value: String::from("v1.5.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Bitwig Studio 5 3") },
        RegValue { name: "Publisher",       value: String::from("Bitwig") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Bitwig Studio 5 3\\uninstall.exe\"") },
    ]
}
