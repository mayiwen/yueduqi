//// 一文小说阅读器 前端启动页 马一文  src\main.rs
mod app;
mod book;
mod mayiwen;
mod myw;
mod util;
use app::App;
use dioxus::prelude::*;
use dioxus_logger::tracing::Level;

fn main() {
    dioxus_logger::init(Level::INFO).expect("failed to init logger");
    launch(App);
}
