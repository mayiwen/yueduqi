//// 前端主界面 src\app.rs
#![allow(non_snake_case)]
use crate::book;
use crate::myw;
use crate::myw::Background;
use crate::myw::BackgroundColor;
use crate::myw::Color;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use web_sys::window;
static CSS: Asset = asset!("/assets/main.css");
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    pub async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}
#[derive(Serialize, Deserialize)]
pub struct GreetArgs<'a> {
    pub name: &'a str,
}
/// 一文小说阅读器 前端页面
/// rust wasm 前端框架 dioxus
pub fn App() -> Element {
    let mut super_message_signal: Signal<Vec<myw::MessageItem>> = use_signal(|| vec![]);
    let mut base64: Signal<BackgroundColor> = use_signal(|| BackgroundColor {
        base64: "".to_string(),
    });
    let mut color: Signal<Color> = use_signal(|| Color {
        color: "".to_string(),
    });
    let mut backg: Signal<Background> = use_signal(|| Background {
        color: "".to_string(),
    });
    let mut platform: Signal<String> = use_signal(|| "".to_string());
    // super_message_signal.
    use_context_provider(|| super_message_signal);
    use_context_provider(|| base64);
    use_context_provider(|| color);
    use_context_provider(|| backg);
    let mut is_main_page = use_signal(|| true);
    provide_context(use_signal(|| {
        vec![
            myw::MessageItem {
                t: myw::MessageType::INFO,
                m: "欢迎使用一文小说阅读器".to_string(),
                pin: false,
            },
            myw::MessageItem {
                t: myw::MessageType::INFO,
                m: "https://mayiwen.com/yueduqi".to_string(),
                pin: false,
            },
        ]
    }));
    let min_click = move || {
        web_sys::console::log_1(&"up click ".into());
        spawn(async move {
            let a = 1;
            let args = serde_wasm_bindgen::to_value(&a).unwrap();
            invoke("minimize_window", args).await;
        });
    };
    let max_click = move || {
        web_sys::console::log_1(&"up click ".into());
        spawn(async move {
            let a = 1;
            let args = serde_wasm_bindgen::to_value(&a).unwrap();
            invoke("maximize_window", args).await;
        });
    };
    let close_click = move || {
        web_sys::console::log_1(&"up click ".into());
        spawn(async move {
            let a = 1;
            let args = serde_wasm_bindgen::to_value(&a).unwrap();
            invoke("close_window", args).await;
        });
    };
    let change_book_status = move |e: bool| {
        is_main_page.set(e);
    };
    let show_info = move || {
        web_sys::console::log_1(&"up click ".into());
        spawn(async move {
            let mut messages = consume_context::<Signal<Vec<myw::MessageItem>>>();
            messages.write().push(myw::MessageItem {
                t: myw::MessageType::INFO,
                m: "提示：如果您导入的书籍非uft8编码，将触发转码操作，50M的txt可能需要10数秒。请稍待再操作。".to_string(),
                pin: false,
            });
        });
    };
    use_effect(move || {
        if let Some(window) = window() {
            if let Some(document) = window.document() {
                if let Some(body) = document.body() {
                    let style_str = format!(
                        r#"
                        background-image: url({});
                        background-color: {};
                        "#,
                        base64().base64,
                        backg.read().color
                    );
                    // 设置 html 元素
                    if let Some(html_element) = document.document_element() {
                        let _ = html_element.set_attribute("style", &style_str);
                    }
                    // 设置 body 元素
                    if let Some(body) = document.body() {
                        let _ = body.set_attribute("style", &style_str);
                    }
                }
            }
        }
    });
    rsx! {
        link { rel: "stylesheet", href: CSS }
        myw::AddMessage {}
        div {
            style: "height: 100%;  color: {color().color}; ",
            onmounted: move |data: Event<MountedData>| {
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
                            if ret != 1 { "none" } else { "black" },
                        )
                        .unwrap_or_else(|_| {});
                    spawn(async move {
                        let a = "".to_string();
                        let args = serde_wasm_bindgen::to_value(&a).unwrap();
                        let new_msg: String = invoke("platform", args)
                            .await
                            .as_string()
                            .unwrap_or_else(|| "".to_string());
                        platform.set(new_msg);
                    });
                    let ret = match crate::util::storage::load_from_local_storage_string(
                        "color",
                    ) {
                        Ok(ret) => ret,
                        Err(_) => Some("".to_string()),
                    };
                    let ret = match ret {
                        Some(ret) => ret,
                        None => "".to_string(),
                    };
                    color.write().color = ret;
                    let ret = match crate::util::storage::load_from_local_storage_string("bg") {
                        Ok(ret) => ret,
                        Err(_) => Some("".to_string()),
                    };
                    let ret = match ret {
                        Some(ret) => ret,
                        None => "".to_string(),
                    };
                    backg.write().color = ret;
                    let ret = match crate::util::storage::load_from_local_storage_string("bgi") {
                        Ok(ret) => ret,
                        Err(_) => Some("".to_string()),
                    };
                    let ret = match ret {
                        Some(ret) => ret,
                        None => "".to_string(),
                    };
                    base64.write().base64 = ret;
                }
            },
            div {
                style: "height: 32px;cursor: move;",
                "data-tauri-drag-region": "true",
                div { style: "float: right",
                    if platform() != "android".to_string() && platform() != "ios".to_string() {
                        myw::Button {
                            border: "none",
                            style: "width: 40px",
                            onclick: move |_| min_click(),
                            myw::icon::Minimize {}
                        }
                        myw::Button {
                            border: "none",
                            style: "width: 40px",
                            onclick: move |_| max_click(),
                            myw::icon::Maximize {}
                        }
                    }
                    if platform() != "ios".to_string() {
                        myw::Button {
                            border: "none",
                            style: "width: 40px",
                            onclick: move |_| close_click(),
                            myw::icon::Closer {}
                        }
                    }
                }
                if is_main_page() {
                    div { style: "display: inline-block; ",
                        myw::Button { onclick: move |_| show_info(), myw::icon::Myw {} }
                    }
                }
                span {
                    style: "margin-left: 23px; cursor: move;",
                    "data-tauri-drag-region": "true",
                }
            }
            div { style: "height: calc(100% - 32px); overflow: auto",
                book::Index { change_book_status }
            }
        }
    }
}
