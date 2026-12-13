//! Windows registry read helpers for Spitfire Audio Bbcso Discover.

pub const APP_KEY: &str = "Software\\Spitfire\\Spitfire Audio Bbcso Discover";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Spitfire Audio Bbcso Discover";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Spitfire Audio Bbcso Discover") },
        RegValue { name: "Version",     value: String::from("v4.5.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Spitfire Audio Bbcso Discover") },
        RegValue { name: "Publisher",       value: String::from("Spitfire") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Spitfire Audio Bbcso Discover\\uninstall.exe\"") },
    ]
}
