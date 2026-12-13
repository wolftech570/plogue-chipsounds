//! Windows registry read helpers for Plogue Chipsounds.

pub const APP_KEY: &str = "Software\\Plogue\\Plogue Chipsounds";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Plogue Chipsounds";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Plogue Chipsounds") },
        RegValue { name: "Version",     value: String::from("v1.5.22") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Plogue Chipsounds") },
        RegValue { name: "Publisher",       value: String::from("Plogue") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Plogue Chipsounds\\uninstall.exe\"") },
    ]
}
