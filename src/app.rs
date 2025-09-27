#![allow(non_snake_case)]

use crate::book;
use crate::mayiwen;
use crate::myw;
use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use web_sys::window;
static CSS: Asset = asset!("/assets/main.css");
static TAURI_ICON: Asset = asset!("/assets/tauri.svg");
static DIOXUS_ICON: Asset = asset!("/assets/dioxus.png");

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"])]
    pub async fn invoke(cmd: &str, args: JsValue) -> JsValue;
}

#[derive(Serialize, Deserialize)]
pub struct GreetArgs<'a> {
    pub name: &'a str,
}

pub fn App() -> Element {
    // let mut name = use_signal(|| String::new());
    // let mut greet_msg = use_signal(|| String::new());

    // let greet = move |_: FormEvent| async move {
    //     if name.read().is_empty() {
    //         return;
    //     }

    //     let name = name.read();
    //     let args = serde_wasm_bindgen::to_value(&GreetArgs { name: &*name }).unwrap();
    //     // Learn more about Tauri commands at https://tauri.app/develop/calling-rust/
    //     let new_msg = invoke("greet", args).await.as_string().unwrap();
    //     greet_msg.set(new_msg);
    // };

    // 定义一个全局的变量，给所有的组件使用。
    //
    let mut super_message_signal: Signal<Vec<myw::MessageItem>> = use_signal(|| vec![]);
    let mut platform: Signal<String> = use_signal(|| "".to_string());
    // super_message_signal.
    use_context_provider(|| super_message_signal);
    // myw::AppState::new();
    //   // 提供共享状态（与你的原代码完全兼容）
    provide_context(use_signal(|| {
        vec![
            myw::MessageItem {
                t: myw::MessageType::INFO,
                m: "欢迎使用诺若电子书阅读器".to_string(),
                pin: false,
            },
            myw::MessageItem {
                t: myw::MessageType::INFO,
                m: "https://mayiwen.com/nuoruo".to_string(),
                pin: false,
            },
        ]
    }));
    let min_click = move || {
        web_sys::console::log_1(&"up click ".into());
        spawn(async move {
            let a = 1;
            let args = serde_wasm_bindgen::to_value(&a).unwrap();
            let js_value: JsValue = invoke("minimize_window", args).await;
        });
    };
    let max_click = move || {
        web_sys::console::log_1(&"up click ".into());
        spawn(async move {
            let a = 1;
            let args = serde_wasm_bindgen::to_value(&a).unwrap();
            let js_value: JsValue = invoke("maximize_window", args).await;
        });
    };
    let close_click = move || {
        web_sys::console::log_1(&"up click ".into());
        spawn(async move {
            let a = 1;
            let args = serde_wasm_bindgen::to_value(&a).unwrap();
            let js_value: JsValue = invoke("close_window", args).await;
        });
    };
    rsx! {
        link { rel: "stylesheet", href: CSS }
        myw::AddMessage {}
        div {
            style: "height: 100%",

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
                }
            },
            div {
                style: "height: 32px;cursor: move;",

                // background-color: pink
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
                div { style: "display: inline-block; ",
                    myw::Button { myw::icon::Myw {} }
                }

                span {
                    style: "margin-left: 23px; cursor: move;",
                    "data-tauri-drag-region": "true",
                    ""

                }
            }
            div { style: "height: calc(100% - 32px); overflow: auto", book::Index {} }


        }
    }
}
