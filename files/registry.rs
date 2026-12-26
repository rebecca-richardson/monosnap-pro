//! Windows registry read helpers for Monosnap Pro.

pub const APP_KEY: &str = "Software\\Monosnap\\Monosnap Pro";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Monosnap Pro";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Monosnap Pro") },
        RegValue { name: "Version",     value: String::from("v2.5.8") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Monosnap Pro") },
        RegValue { name: "Publisher",       value: String::from("Monosnap") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Monosnap Pro\\uninstall.exe\"") },
    ]
}
