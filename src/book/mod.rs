// 页面切换逻辑处理 src\book\mod.rs
use crate::{
    book::models::{Book, ChangeLocalBook},
    myw,
};
use dioxus::prelude::*;
mod book_list;
mod book_read;
mod book_read_setting;
pub mod models;
// 一文小说阅读器 主界面
#[component]
pub fn Index(change_book_status: EventHandler<bool>) -> Element {
    let mut messages = consume_context::<Signal<Vec<myw::MessageItem>>>();
    let mut select_book = use_signal(|| Book {
        path: String::from(""),
        name: String::from(""),
        total_line: 0,
        line_index: 0,
        font_index: 0,
    });
    let mut is_book_list = use_signal(|| true);
    // 添加一个专门的信号来强制重绘
    let mut force_rerender = use_signal(|| 0);
    let book_click = move |book: Book| {
        messages.write().push(myw::MessageItem {
            t: myw::MessageType::INFO,
            m: book.path.clone(),
            pin: false,
        });
        select_book.set(book);
        is_book_list.set(false);
        change_book_status.call(false);
    };
    // 新添加的信号：控制 book_read::I 的显示
    let mut show_book_read = use_signal(|| true);
    let back_click = move |bol: bool| {
        is_book_list.set(bol);
        change_book_status.call(bol);
    };
    let resize_change = move |bol: bool| {
        // 先隐藏 book_read::I
        show_book_read.set(false);
        // 使用 spawn 来确保在下一个渲染周期重新显示
        spawn(async move {
            // 等待一个微任务，确保 UI 已经更新
            gloo_timers::future::TimeoutFuture::new(0).await;
            // 重新显示 book_read::I
            show_book_read.set(true);
            // 更新重绘计数器
            force_rerender.set(force_rerender() + 1);
        });
    };
    let change_local_book = move |book: ChangeLocalBook| {
        select_book.write().line_index = book.row_index;
        select_book.write().font_index = book.font_index;
        let mut vec: Vec<Book> = vec![];
        vec = match crate::util::storage::load_books() {
            Ok(ret) => ret,
            Err(_) => vec,
        };
        let path = select_book().path;
        // 查找并更新匹配的书籍
        if let Some(found_book) = vec.iter_mut().find(|b| b.path == path) {
            found_book.line_index = book.row_index;
            found_book.font_index = book.font_index;
        }
        crate::util::storage::save_books(&vec);
    };
    let change_local_book_line_index = move |line_index: u64| {
        select_book.write().line_index = line_index;
        select_book.write().font_index = 0;
        let mut vec: Vec<Book> = vec![];
        vec = match crate::util::storage::load_books() {
            Ok(ret) => ret,
            Err(_) => vec,
        };
        let path = select_book().path;
        // 查找并更新匹配的书籍
        if let Some(found_book) = vec.iter_mut().find(|b| b.path == path) {
            found_book.line_index = line_index;
            found_book.font_index = 0;
        }
        crate::util::storage::save_books(&vec);
    };
    // 关键：在rsx外部读取信号值以建立依赖关系
    let current_rerender_count = force_rerender();
    let resize_change_clone = resize_change.clone();
    let change_local_book_clone = change_local_book.clone();
    let select_book_clone = select_book.clone();
    rsx! {
        div { style: "height: 100%",
            {
                force_rerender();
                ""
            }
            if *is_book_list.read() {
                book_list::I { is_book_list, book_click }
            } else {
                div { style: "height: 100%", class: "this_is_pink",
                    if show_book_read() {
                        book_read::I {
                            key: force_rerender().to_string(),
                            is_book_list,
                            back_click,
                            resize_change: resize_change_clone,
                            select_book,
                            change_local_book: change_local_book_clone,
                        }
                    }
                    book_read_setting::I {
                        resize_change,
                        select_book: select_book_clone,
                        change_local_book_line_index,
                    }
                }
            }
        }
    }
}
