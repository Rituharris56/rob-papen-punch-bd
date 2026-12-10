//! Windows registry read helpers for Rob Papen Punch Bd.

pub const APP_KEY: &str = "Software\\Rob\\Rob Papen Punch Bd";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Rob Papen Punch Bd";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Rob Papen Punch Bd") },
        RegValue { name: "Version",     value: String::from("v4.5.3") },
        RegValue { name: "Channel",     value: String::from("beta") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Rob Papen Punch Bd") },
        RegValue { name: "Publisher",       value: String::from("Rob") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Rob Papen Punch Bd\\uninstall.exe\"") },
    ]
}
