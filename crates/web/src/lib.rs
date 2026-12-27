#![forbid(unsafe_code)]
#![cfg(target_family = "wasm")]

mod console;

use wasm_bindgen::prelude::wasm_bindgen;
use web_sys::FileSystemDirectoryHandle;

#[wasm_bindgen(start)]
pub fn start() {
    console_error_panic_hook::set_once();
    console::install();
    client::shell::run();
}

#[wasm_bindgen]
pub fn set_stats(show: bool) {
    client::shell::set_stats(show);
}

#[wasm_bindgen]
pub fn use_plugin_folder(folder: FileSystemDirectoryHandle) {
    client::shell::use_plugin_folder(folder);
}
