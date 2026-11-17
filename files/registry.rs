//! Windows registry read helpers for Creo Parametric 11.

pub const APP_KEY: &str = "Software\\Creo\\Creo Parametric 11";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Creo Parametric 11";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Creo Parametric 11") },
        RegValue { name: "Version",     value: String::from("v1.2.23") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Creo Parametric 11") },
        RegValue { name: "Publisher",       value: String::from("Creo") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Creo Parametric 11\\uninstall.exe\"") },
    ]
}
