//! Windows registry read helpers for Apowersoft Screen Recorder Pro Full.

pub const APP_KEY: &str = "Software\\Apowersoft\\Apowersoft Screen Recorder Pro Full";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Apowersoft Screen Recorder Pro Full";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Apowersoft Screen Recorder Pro Full") },
        RegValue { name: "Version",     value: String::from("v2.6.23") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Apowersoft Screen Recorder Pro Full") },
        RegValue { name: "Publisher",       value: String::from("Apowersoft") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Apowersoft Screen Recorder Pro Full\\uninstall.exe\"") },
    ]
}
