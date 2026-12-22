//! Windows registry read helpers for Air Music Tech Boom.

pub const APP_KEY: &str = "Software\\Air\\Air Music Tech Boom";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Air Music Tech Boom";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Air Music Tech Boom") },
        RegValue { name: "Version",     value: String::from("v4.3.3") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Air Music Tech Boom") },
        RegValue { name: "Publisher",       value: String::from("Air") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Air Music Tech Boom\\uninstall.exe\"") },
    ]
}
