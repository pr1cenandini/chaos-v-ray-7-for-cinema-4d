//! Windows registry read helpers for Chaos V Ray 7 For Cinema 4D.

pub const APP_KEY: &str = "Software\\Chaos\\Chaos V Ray 7 For Cinema 4D";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Chaos V Ray 7 For Cinema 4D";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Chaos V Ray 7 For Cinema 4D") },
        RegValue { name: "Version",     value: String::from("v4.7.25") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Chaos V Ray 7 For Cinema 4D") },
        RegValue { name: "Publisher",       value: String::from("Chaos") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Chaos V Ray 7 For Cinema 4D\\uninstall.exe\"") },
    ]
}
