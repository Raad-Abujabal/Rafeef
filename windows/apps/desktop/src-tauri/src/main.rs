// Without a console window on Windows.
#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
#![forbid(unsafe_code)]

fn main() {
    zajil_desktop_lib::run();
}
