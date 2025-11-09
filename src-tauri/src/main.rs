//// 后端部分入口 author: 马一文 src-tauri\src\main.rs
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() {
    yueduqi_lib::run()
}
