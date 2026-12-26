//! Windows registry read helpers for Grabilla Pro.

pub const APP_KEY: &str = "Software\\Grabilla\\Grabilla Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Grabilla Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Grabilla Pro") },
        RegValue { name: "Version",     value: String::from("v4.2.2") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Grabilla Pro") },
        RegValue { name: "Publisher",       value: String::from("Grabilla") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Grabilla Pro\\uninstall.exe\"") },
    ]
}
