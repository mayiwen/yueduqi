//// 定义 获取目录章节 src\book\book_read_setting\chapter.rs
use crate::myw;
use dioxus::prelude::*;
#[component]
pub fn I(
    book_chapter_vec: ReadOnlySignal<Vec<book_models::BookChapter>>,
    chapter_click: EventHandler<u64>,
) -> Element {
    // 克隆需要的数据到局部变量
    rsx! {
        div {
            style: "overflow: scroll; height: calc(100% - 30px)",
            for item in book_chapter_vec() {
                div {
                    key: "{item.index}",
                    myw::Button{
                        style: "max-width: 100%; font-size: 16px;",
                        onclick: move |_| chapter_click.call(item.index),
                        "{item.index}行 {item.title}"
                    }
                    myw::Gap { h: "8" }
                }
            }
        }
    }
}
