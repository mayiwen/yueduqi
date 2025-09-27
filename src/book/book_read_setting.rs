use crate::{
    app::invoke,
    book::models::{Book, ChangeLocalBook},
    myw,
};
use book_models::{self, convert_to_fonts, Font, ResCom, YiwenReadOutput};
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
                        });
                    } else {}
                },
                if is_show() {
                    "诺若↑"
                } else {
                    "诺若↓"
                }
            }
            if is_show() {
                div { style: "display: inline-block; position: fixed; top: 30px; left: 1px; width:calc(100% - 4px); height: 210px; opacity: 0.98;
                    border: 1px solid var(--myw-border); background-color: var(--myw-bc) ",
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
                    myw::Button { onclick: move || { jump_page.set(if jump_page + 10 > 18446744073709500000{ 18446744073709500000 } else {jump_page + 10} ) }, "加10" }
                    myw::Gap { w: "10" }
                    myw::Button { onclick: move || { jump_page.set(if jump_page + 100 > 18446744073709500000{ 18446744073709500000 } else {jump_page + 100} ) }, "加100" }
                    myw::Gap { w: "10" }
                    myw::Button { onclick: move || { jump_page.set(if jump_page + 1000 > 18446744073709500000{ 18446744073709500000 } else {jump_page + 1000} ) }, "加1000" }
                    myw::Gap { w: "10" }
                    myw::Button { onclick: move || { jump_page.set(if jump_page + 10000 > 18446744073709500000{ 18446744073709500000 } else {jump_page + 10000} ) }, "加10000" }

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
                        value: "{jump_page}",
                        oninput: move |event| {
                            let input_str = event.value();
                            match input_str.parse::<u64>() {
                                Ok(num) => {
                                    jump_page.set(num);
                                }
                                Err(_e) => {
                                    jump_page.set(0);
                                    println!("请输入有效的数字");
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
                        option { value: 24, "24" }
                        option { value: 30, "30" }
                        option { value: 40, "40" }
                        option { value: 50, "50" }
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
                    myw::Gap { h: "10" }
                    div { class: "tac" }
                                // "{select_book().path}"
                }
            }
        }
    }
}
