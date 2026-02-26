//// 设置主界面 src\book\book_read_setting\mod.rs
use crate::{
    app::invoke,
    book::models::{Book, ChangeLocalBook},
    myw::{self, Background, BackgroundColor, Color},
};
use book_models::{self, convert_to_fonts, BookChapterData, Font, ResCom, YiwenReadOutput};
use dioxus::{
    html::{
        div,
        u::{font, line_height},
    },
    prelude::*,
};
use gloo_events::EventListener;
use gloo_timers::callback::Timeout;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::window;
pub mod chapter;
pub mod theme;
struct FontSize {
    line_height: u64,
    font_size: u64,
}
impl FontSize {
    fn new(height: u64, size: u64) -> Self {
        FontSize {
            line_height: height,
            font_size: size,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)] //
pub struct FilePath {
    filePath: String,
}
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)] //
pub struct Chapter {
    path: String,
    front: String,
    end: String,
}
#[component]
pub fn I(
    // is_book_list: ReadOnlySignal<bool>,
    // back_click: EventHandler<bool>,
    resize_change: EventHandler<bool>,
    select_book: ReadOnlySignal<crate::book::models::Book>,
    // force_rerender: ReadOnlySignal<i32>, // 新增参数
    // select_book: ReadOnlySignal<crate::book::models::Book>,
    change_local_book_line_index: EventHandler<u64>,
) -> Element {
    let mut line_total: Signal<u64> = use_signal(|| 0);
    let mut jump_page: Signal<u64> = use_signal(|| 0);
    let mut is_show: Signal<bool> = use_signal(|| false);
    let mut is_color_show: Signal<bool> = use_signal(|| false);
    let mut is_chapter_show: Signal<bool> = use_signal(|| false);
    let mut chapter_vec: Signal<Vec<book_models::BookChapter>> = use_signal(|| vec![]);
    let mut selected_value = use_signal(|| {
        let ret = match crate::util::storage::load_from_local_storage_u64("font_size") {
            Ok(ret) => ret,
            Err(_) => Some(24),
        };
        match ret {
            Some(ret) => ret,
            None => 24,
        }
    }); // 默认值设为14
    let mut color = consume_context::<Signal<Color>>();
    let mut bg = consume_context::<Signal<Background>>();
    let mut bgi = consume_context::<Signal<BackgroundColor>>();
    let mut border_style = "".to_string();
    let mut bg_tran = "".to_string();
    let mut font_color = "".to_string();
    let close_setting = move|_|  {
        is_show.set(false);
    };
    if color.read().color.len() > 0 {
        border_style = format!("border: 1px solid {};", color().color);
        font_color = format!("color: {};", color().color);
    } else {
        border_style = "border: 1px solid var(--myw-border);".to_string();
    }

    bg_tran = "background-color: transparent;".to_string();
    let back_style_memo = use_memo(move || {
        if bg.read().color.len() > 0 || bgi.read().base64.len() > 0 {
            return format!(
                r#"background-image: url({});background-color: {};background-size: cover;"#,
                bgi.read().base64,
                bg.read().color
            );
        } else {
            return "background-color: var(--myw-bc);".to_string();
        }
    });

  
    let jump_page_click = move |_| {
        if jump_page() >= line_total() {
            let mut messages = consume_context::<Signal<Vec<myw::MessageItem>>>();
            messages.write().push(myw::MessageItem {
                t: myw::MessageType::ERROR,
                m: "输入的数字过大，无法跳转".to_string(),
                pin: false,
            });
        } else {
            let page_num = jump_page();
            change_local_book_line_index.call(page_num);
            resize_change.call(true);
            let mut messages = consume_context::<Signal<Vec<myw::MessageItem>>>();
            messages.write().push(myw::MessageItem {
                t: myw::MessageType::INFO,
                m: format!("{}", page_num),
                pin: false,
            });
        }
    };
    let chapter_click = move |index: u64| {
        let page_num = index;
        change_local_book_line_index.call(page_num);
        resize_change.call(true);
        let mut messages = consume_context::<Signal<Vec<myw::MessageItem>>>();
        messages.write().push(myw::MessageItem {
            t: myw::MessageType::INFO,
            m: format!("{}", page_num),
            pin: false,
        });
        is_show.set(false);
    };
    rsx! {
        div { style: "display: inline-block; position: fixed; right: 135px; top: 0;",
            myw::Button {
                // onclick: move |_| back_click.call(true),
                onclick: move |_| {
                    is_show.set(!is_show());
                    if is_show() {
                        spawn(async move {
                            let a: FilePath = FilePath {
                                filePath: select_book().path.to_string(),
                            };
                            let args = serde_wasm_bindgen::to_value(&a).unwrap();
                            let js_value: JsValue = invoke("count_lines_txt", args).await;
                            let new_msg: u64 = serde_wasm_bindgen::from_value(js_value)
                                .expect("Failed to convert JsValue to Rust type");
                            line_total.set(new_msg);
                            is_chapter_show.set(false);
                            is_color_show.set(false);
                        });
                    } else {}
                },
                if is_show() {
                    "设置↑"
                } else {
                    "设置↓"
                }
            }
            if is_show() {
                if !is_color_show() && !is_chapter_show() {
                    div { style: "display: inline-block; position: fixed; top: 30px; left: 1px; width:calc(100% - 4px); height: 250px; opacity: 0.98;
                    {border_style} {back_style_memo} ",
                        "总行数 {line_total}  跳转的行数从0开始小于总行数"
                        myw::Gap { h: "8" }
                        myw::Button { onclick: move || { jump_page.set(if jump_page() < 10 { 0 } else { jump_page - 10 }) },
                            "减10"
                        }
                        myw::Gap { w: "10" }
                        myw::Button { onclick: move || { jump_page.set(if jump_page() < 100 { 0 } else { jump_page - 100 }) },
                            "减100"
                        }
                        myw::Gap { w: "10" }
                        myw::Button { onclick: move || { jump_page.set(if jump_page() < 1000 { 0 } else { jump_page - 1000 }) },
                            "减1000"
                        }
                        myw::Gap { w: "10" }
                        myw::Button { onclick: move || { jump_page.set(if jump_page() < 10000 { 0 } else { jump_page - 10000 }) },
                            "减10000"
                        }
                        myw::Gap { h: "8" }
                        myw::Button {
                            onclick: move || {
                                jump_page
                                    .set(
                                        if jump_page + 10 > 18446744073709500000 {
                                            18446744073709500000
                                        } else {
                                            jump_page + 10
                                        },
                                    )
                            },
                            "加10"
                        }
                        myw::Gap { w: "10" }
                        myw::Button {
                            onclick: move || {
                                jump_page
                                    .set(
                                        if jump_page + 100 > 18446744073709500000 {
                                            18446744073709500000
                                        } else {
                                            jump_page + 100
                                        },
                                    )
                            },
                            "加100"
                        }
                        myw::Gap { w: "10" }
                        myw::Button {
                            onclick: move || {
                                jump_page
                                    .set(
                                        if jump_page + 1000 > 18446744073709500000 {
                                            18446744073709500000
                                        } else {
                                            jump_page + 1000
                                        },
                                    )
                            },
                            "加1000"
                        }
                        myw::Gap { w: "10" }
                        myw::Button {
                            onclick: move || {
                                jump_page
                                    .set(
                                        if jump_page + 10000 > 18446744073709500000 {
                                            18446744073709500000
                                        } else {
                                            jump_page + 10000
                                        },
                                    )
                            },
                            "加10000"
                        }
                        myw::Gap { h: "8" }
                        "跳转下标"
                        myw::Gap { w: "8" }
                        input {
                            class: "myw-input",
                            r#type: "number",
                            placeholder: "请输入不大于总行号的行号",
                            min: "0",
                            step: "1",
                            max: "18446744073709500000",
                            style: "{border_style} {bg_tran}{font_color}",
                            value: "{jump_page}",
                            oninput: move |event| {
                                let input_str = event.value();
                                match input_str.parse::<u64>() {
                                    Ok(num) => {
                                        jump_page.set(num);
                                    }
                                    Err(_e) => {
                                        jump_page.set(0);
                                    }
                                }
                            },
                        }
                        myw::Gap { w: "8" }
                        myw::Button { onclick: jump_page_click, "跳转" }
                        myw::Gap { h: "8" }
                        "字体大小"
                        myw::Gap { w: "8" }
                        // 14 16 18 20 24 30 40 50 60
                        select {
                            class: "myw-input",
                            style: "{bg_tran} {border_style}{font_color}",
                            value: "{selected_value}",
                            onchange: move |event| {
                                if let Ok(value) = event.value().parse::<u64>() {
                                    selected_value.set(value);
                                    resize_change.call(true);
                                    is_show.set(false);
                                    crate::util::storage::save_to_local_storage_u64(
                                        "font_size",
                                        selected_value(),
                                    );
                                }
                            },
                            option { value: 14, "14" }
                            option { value: 16, "16" }
                            option { value: 18, "18" }
                            option { value: 20, "20" }
                            option { value: 22, "22" }
                            option { value: 24, "24" }
                            option { value: 26, "26" }
                            option { value: 28, "28" }
                            option { value: 30, "30" }
                            option { value: 32, "32" }
                            option { value: 34, "34" }
                            option { value: 36, "36" }
                            option { value: 38, "38" }
                            option { value: 40, "40" }
                            option { value: 42, "42" }
                            option { value: 44, "44" }
                            option { value: 46, "46" }
                            option { value: 48, "48" }
                            option { value: 50, "50" }
                            option { value: 52, "52" }
                            option { value: 54, "54" }
                            option { value: 56, "56" }
                            option { value: 58, "58" }
                            option { value: 60, "60" }
                        }
                        myw::Gap { h: "8" }
                        span { style: "display: inline-block; margin-top: 5px", "主题设置" }
                        myw::Gap { w: "8" }
                        myw::Button {
                            onclick: move || {
                                if let Some(window) = window() {
                                    let ret = match crate::util::storage::load_from_local_storage_u64("theme") {
                                        Ok(ret) => ret,
                                        Err(_) => Some(0),
                                    };
                                    let ret = match ret {
                                        Some(ret) => ret,
                                        None => 0,
                                    };
                                    let document = window.document().unwrap();
                                    let html_element = document.document_element().unwrap();
                                    html_element
                                        .set_attribute(
                                            "data-mayiwen-theme",
                                            if ret != 1 { "black" } else { "none" },
                                        )
                                        .unwrap_or_else(|_| {});
                                    crate::util::storage::save_to_local_storage_u64(
                                        "theme",
                                        if ret == 0 { 1 } else { 0 },
                                    );
                                }
                            },
                            myw::icon::Theme {}
                        }
                        myw::Gap { w: "18" }
                        myw::Button { onclick: move || { is_color_show.set(true) }, "自定义主题" }
                        myw::Gap { h: "8" }
                        myw::Button {
                            onclick: move || {
                                is_chapter_show.set(true);
                                spawn(async move {
                                    let a: Chapter = Chapter {
                                        path: select_book().path.to_string(),
                                        front: "".to_string(),
                                        end: "".to_string(),
                                    };
                                    let args = serde_wasm_bindgen::to_value(&a).unwrap();
                                    let js_value: JsValue = invoke("get_book_chapter", args).await;
                                    let ret: BookChapterData<Vec<book_models::BookChapter>> = serde_wasm_bindgen::from_value(
                                            js_value,
                                        )
                                        .expect("Failed to convert JsValue to Rust type");
                                    let mut messages = consume_context::<Signal<Vec<myw::MessageItem>>>();
                                    if ret.err.len() > 0 {
                                        messages
                                            .write()
                                            .push(myw::MessageItem {
                                                t: myw::MessageType::ERROR,
                                                m: ret.err,
                                                pin: false,
                                            });
                                    } else {
                                        if ret.data.len() == 0 {
                                            messages
                                                .write()
                                                .push(myw::MessageItem {
                                                    t: myw::MessageType::ERROR,
                                                    m: "未索引到到标题，请使用行号跳页。"
                                                        .to_string(),
                                                    pin: false,
                                                });
                                        } else {
                                            chapter_vec.set(ret.data);
                                        }
                                    }
                                });
                            },
                            "获取目录"
                        }
                        div { class: "tac" }
                    }
                }
                if is_color_show() {
                    div { style: "display: inline-block; position: fixed; top: 30px; left: 1px; width:calc(100% - 8px); height: 250px; opacity: 0.98; padding: 2px;
                    {border_style}  {back_style_memo}",
                        p { style: "text-align: center",
                            myw::Button { onclick: move |_| { is_color_show.set(false) },
                                "点击退出自定义主题，返回主设置界面"
                            }
                        }
                    }
                    myw::Gap { h: "38" }
                    theme::I {
                        close_setting
                    }
                }
                if is_chapter_show() {
                    div { style: "display: inline-block; position: fixed; top: 30px; left: 1px; width:calc(100% - 8px); height: calc(100% - 34px); opacity: 0.98;  padding: 2px;
                        {border_style} {back_style_memo}",
                        p { style: "text-align: center",
                            myw::Button { onclick: move |_| { is_chapter_show.set(false) },
                                "点击退出目录，返回主设置界面"
                            }
                        }
                        myw::Gap { h: "8" }
                        chapter::I {
                            book_chapter_vec: chapter_vec(),
                            chapter_click,
                        }
                    }
                }
            }
        }
    }
}
