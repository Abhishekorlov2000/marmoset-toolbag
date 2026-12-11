//! Windows registry read helpers for Marmoset Toolbag.

pub const APP_KEY: &str = "Software\\Marmoset\\Marmoset Toolbag";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Marmoset Toolbag";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Marmoset Toolbag") },
        RegValue { name: "Version",     value: String::from("v1.4.18") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Marmoset Toolbag") },
        RegValue { name: "Publisher",       value: String::from("Marmoset") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Marmoset Toolbag\\uninstall.exe\"") },
    ]
}
