//! Windows registry read helpers for Kv331 Synthmaster 3.

pub const APP_KEY: &str = "Software\\Kv331\\Kv331 Synthmaster 3";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Kv331 Synthmaster 3";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Kv331 Synthmaster 3") },
        RegValue { name: "Version",     value: String::from("v4.9.13") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Kv331 Synthmaster 3") },
        RegValue { name: "Publisher",       value: String::from("Kv331") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Kv331 Synthmaster 3\\uninstall.exe\"") },
    ]
}
