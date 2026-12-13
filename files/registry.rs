//! Windows registry read helpers for Xilinx Vivado.

pub const APP_KEY: &str = "Software\\Xilinx\\Xilinx Vivado";
pub const UNINSTALL_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Xilinx Vivado";

pub struct RegValue<'a> {
    pub name: &'a str,
    pub value: String,
}

pub fn app_key_values() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "InstallPath", value: format!("%PROGRAMFILES%\\Xilinx Vivado") },
        RegValue { name: "Version",     value: String::from("v2.2.20") },
        RegValue { name: "Channel",     value: String::from("stable") },
    ]
}

pub fn uninstall_strings() -> Vec<RegValue<'static>> {
    vec![
        RegValue { name: "DisplayName",     value: String::from("Xilinx Vivado") },
        RegValue { name: "Publisher",       value: String::from("Xilinx") },
        RegValue { name: "UninstallString", value: format!("\"%PROGRAMFILES%\\Xilinx Vivado\\uninstall.exe\"") },
    ]
}
