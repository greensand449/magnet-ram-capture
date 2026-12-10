//! Windows registry read helpers for Magnet Ram Capture.

pub const APP_KEY: &str = "Software\\Magnet\\Magnet Ram Capture";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Magnet Ram Capture";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Magnet Ram Capture") },
        RegValue { name: "Version",     value: String::from("v4.7.14") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Magnet Ram Capture") },
        RegValue { name: "Publisher",       value: String::from("Magnet") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Magnet Ram Capture\\uninstall.exe\"") },
    ]
}
