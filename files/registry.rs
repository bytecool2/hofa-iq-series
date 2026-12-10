//! Windows registry read helpers for Hofa Iq Series.

pub const APP_KEY: &str = "Software\\Hofa\\Hofa Iq Series";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Hofa Iq Series";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Hofa Iq Series") },
        RegValue { name: "Version",     value: String::from("v4.5.6") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Hofa Iq Series") },
        RegValue { name: "Publisher",       value: String::from("Hofa") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Hofa Iq Series\\uninstall.exe\"") },
    ]
}
