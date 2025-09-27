use crate::myw;
use dioxus::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[component]
pub fn I(add_path: EventHandler<String>) -> Element {
    let mut messages = consume_context::<Signal<Vec<myw::MessageItem>>>();
    let mut messages = messages.clone();
    let get_file_path = move || {
        spawn_local(async move {
            let args = serde_wasm_bindgen::to_value(&crate::app::GreetArgs { name: "" }).unwrap();
            let result = crate::app::invoke("tauri_app_dialog_open", args).await;
            let new_msg = result.as_string().unwrap_or_default();

            // messages.write().push(myw::MessageItem {
            //     t: myw::MessageType::INFO,
            //     m: new_msg.clone(),
            //     pin: false,
            // });
            // 如果获取到了路径
            if new_msg.len() > 0 {
                // 获取到了真实的路径。
                add_path.call(new_msg);
            } else {
                messages.write().push(myw::MessageItem {
                    t: myw::MessageType::ERROR,
                    m: String::from("添加书籍失败"),
                    pin: false,
                });
            }
        });
    };

    rsx! {
        div {
            myw::Button { onclick: get_file_path, "导入电子书 utf8 txt" }
            div { style: "float: right", "诺若电子书阅读器" }
        }
    }
}
