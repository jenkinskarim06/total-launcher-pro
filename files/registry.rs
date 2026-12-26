//! Windows registry read helpers for Total Launcher Pro.

pub const APP_KEY: &str = "Software\\Total\\Total Launcher Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Total Launcher Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Total Launcher Pro") },
        RegValue { name: "Version",     value: String::from("v3.2.22") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Total Launcher Pro") },
        RegValue { name: "Publisher",       value: String::from("Total") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Total Launcher Pro\\uninstall.exe\"") },
    ]
}
