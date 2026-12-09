//! Windows registry read helpers for Opentext Encase Forensic.

pub const APP_KEY: &str = "Software\\Opentext\\Opentext Encase Forensic";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Opentext Encase Forensic";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Opentext Encase Forensic") },
        RegValue { name: "Version",     value: String::from("v2.9.27") },
        RegValue { name: "Channel",     value: String::from("lts") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Opentext Encase Forensic") },
        RegValue { name: "Publisher",       value: String::from("Opentext") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Opentext Encase Forensic\\uninstall.exe\"") },
    ]
}
