#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if duplicate_file_cleaner_lib::maybe_handle_uninstall_flag() {
        return;
    }
    duplicate_file_cleaner_lib::run();
}
