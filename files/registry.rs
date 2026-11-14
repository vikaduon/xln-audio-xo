//! Windows registry read helpers for Xln Audio Xo.

pub const APP_KEY: &str = "Software\\Xln\\Xln Audio Xo";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Xln Audio Xo";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Xln Audio Xo") },
        RegValue { name: "Version",     value: String::from("v1.7.8") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Xln Audio Xo") },
        RegValue { name: "Publisher",       value: String::from("Xln") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Xln Audio Xo\\uninstall.exe\"") },
    ]
}
