//! Windows registry read helpers for Reget Deluxe 5.

pub const APP_KEY: &str = "Software\\Reget\\Reget Deluxe 5";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Reget Deluxe 5";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Reget Deluxe 5") },
        RegValue { name: "Version",     value: String::from("v1.0.11") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Reget Deluxe 5") },
        RegValue { name: "Publisher",       value: String::from("Reget") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Reget Deluxe 5\\uninstall.exe\"") },
    ]
}
