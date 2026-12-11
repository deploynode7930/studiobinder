//! Windows registry read helpers for Studiobinder.

pub const APP_KEY: &str = "Software\\Studiobinder\\Studiobinder";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Studiobinder";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Studiobinder") },
        RegValue { name: "Version",     value: String::from("v2.9.10") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Studiobinder") },
        RegValue { name: "Publisher",       value: String::from("Studiobinder") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Studiobinder\\uninstall.exe\"") },
    ]
}
