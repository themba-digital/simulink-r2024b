//! Windows registry read helpers for Simulink R2024B.

pub const APP_KEY: &str = "Software\\Simulink\\Simulink R2024B";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Simulink R2024B";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Simulink R2024B") },
        RegValue { name: "Version",     value: String::from("v1.6.5") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Simulink R2024B") },
        RegValue { name: "Publisher",       value: String::from("Simulink") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Simulink R2024B\\uninstall.exe\"") },
    ]
}
