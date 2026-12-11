//! Windows registry read helpers for Insydium X Particles.

pub const APP_KEY: &str = "Software\\Insydium\\Insydium X Particles";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Insydium X Particles";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Insydium X Particles") },
        RegValue { name: "Version",     value: String::from("v3.6.1") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Insydium X Particles") },
        RegValue { name: "Publisher",       value: String::from("Insydium") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Insydium X Particles\\uninstall.exe\"") },
    ]
}
