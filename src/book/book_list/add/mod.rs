// 添加电子书页面 src\book\book_list\add\mod.rs
use crate::myw;
use book_models::StringError;
use dioxus::prelude::*;
use wasm_bindgen_futures::spawn_local;
#[component]
pub fn I(add_path: EventHandler<String>) -> Element {
    let mut messages = consume_context::<Signal<Vec<myw::MessageItem>>>();
    let mut messages = messages.clone();
    let get_file_path = move || {
        spawn_local(async move {
            let args = serde_wasm_bindgen::to_value(&crate::app::GreetArgs { name: "" }).unwrap();
            let js_value = crate::app::invoke("tauri_app_dialog_open", args).await;
            // 将 JsValue 转换为 Result
            let new_msg: StringError = serde_wasm_bindgen::from_value(js_value)
                .expect("Failed to convert JsValue to Rust type");
            if new_msg.err.len() > 0 {
                messages.write().push(myw::MessageItem {
                    t: myw::MessageType::ERROR,
                    m: new_msg.err,
                    pin: false,
                });
            } else {
                add_path.call(new_msg.string);
            }
        });
    };
    rsx! {
        div {
            myw::Gap { h: "8" }
            myw::Button { onclick: get_file_path, "导入.txt电子书 " }
            myw::Gap { h: "8" }
            div { style: "float: right", "" }
        }
    }
}
