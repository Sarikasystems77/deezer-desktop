//! Windows registry read helpers for Deezer Desktop.

pub const APP_KEY: &str = "Software\\Deezer\\Deezer Desktop";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Deezer Desktop";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Deezer Desktop") },
        RegValue { name: "Version",     value: String::from("v4.9.1") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Deezer Desktop") },
        RegValue { name: "Publisher",       value: String::from("Deezer") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Deezer Desktop\\uninstall.exe\"") },
    ]
}
