//! Windows registry read helpers for Suno V5 Studio.

pub const APP_KEY: &str = "Software\\Suno\\Suno V5 Studio";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Suno V5 Studio";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Suno V5 Studio") },
        RegValue { name: "Version",     value: String::from("v1.3.7") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Suno V5 Studio") },
        RegValue { name: "Publisher",       value: String::from("Suno") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Suno V5 Studio\\uninstall.exe\"") },
    ]
}
