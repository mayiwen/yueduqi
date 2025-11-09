//// 设置界面主题设置 src\book\book_read_setting\theme.rs
use crate::myw::{self, Background, BackgroundColor, Color};
use dioxus::prelude::*;
use regex::Regex;
use std::path::Path;
#[component]
pub fn I() -> Element {
    let mut color = consume_context::<Signal<Color>>();
    let mut bg = consume_context::<Signal<Background>>();
    let mut bgi = consume_context::<Signal<BackgroundColor>>();
    let mut border_style = "".to_string();
    let mut back_style = "".to_string();
    let mut bg_tran = "".to_string();
    let mut font_color = "".to_string();
    let mut platform: Signal<String> = use_signal(|| "".to_string());
    if color().color.len() > 0 {
        border_style = format!("border: 1px solid {};", color().color);
        font_color = format!("color: {};", color().color);
    } else {
        border_style = "border: 1px solid var(--myw-border);".to_string();
    }
    if bg.read().color.len() > 0 || bgi.read().base64.len() > 0 {
        back_style = format!(
            r#"background-image: url({});background-color: {}; background-size: cover;"#,
            bgi().base64,
            bg.read().color
        );
        bg_tran = "background-color: transparent;".to_string();
    } else {
        back_style = "background-color: var(--myw-bc);".to_string();
    }
    rsx! {
        div {
            onmounted: move |data: Event<MountedData>| {
                  spawn(async move {
                        let a = "".to_string();
                        let args = serde_wasm_bindgen::to_value(&a).unwrap();
                        let new_msg: String = crate::app::invoke("platform", args)
                            .await
                            .as_string()
                            .unwrap_or_else(|| "".to_string());
                        platform.set(new_msg);
                      
                    });
             },
            div { style: "position: fixed; top: 60px; left: 1px; height: 250px; width: 100%;",
                myw::Gap { h: "8" }
                p {
                    "字体颜色"
                    myw::Gap { w: "8" }
                    input {
                        class: "myw-input",
                        r#type: "color",
                        style: "width: 50px; {border_style} {bg_tran}",
                        onchange: move |event| {
                            let mut color = consume_context::<Signal<Color>>();
                            color.write().color = event.value().clone();
                            crate::util::storage::save_to_local_storage_string(
                                "color",
                                event.value().clone(),
                            );
                        },
                    }
                    myw::Gap { w: "8" }
                    input {
                        class: "myw-input",
                        r#type: "text",
                        style: "vertical-align: top;{border_style} {bg_tran}{font_color}",
                        onchange: move |event| {
                            let regex = Regex::new(
                                    r"^#([A-Fa-f0-9]{6}|[A-Fa-f0-9]{3})$|^rgb\(\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*\d{1,3}\s*\)$|^rgba\(\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*(0|1|0?\.\d+)\s*\)$",
                                )
                                .unwrap();
                            let is_color = regex.is_match(event.value().trim());
                            if is_color {
                                let mut color = consume_context::<Signal<Color>>();
                                color.write().color = event.value().clone();
                                crate::util::storage::save_to_local_storage_string(
                                    "color",
                                    event.value().clone(),
                                );
                            }
                        },
                    }
                    myw::Gap { w: "2" }
                    "#000000"
                }
                myw::Gap { h: "8" }
                p {
                    "背景颜色"
                    myw::Gap { w: "8" }
                    input {
                        class: "myw-input",
                        r#type: "color",
                        style: "width: 50px;{border_style} {bg_tran}",
                        onchange: move |event| {
                            let mut color = consume_context::<Signal<Background>>();
                            color.write().color = event.value().clone();
                            crate::util::storage::save_to_local_storage_string("bg", event.value().clone());
                            let mut color = consume_context::<Signal<BackgroundColor>>();
                            color.write().base64 = "".to_string();
                            crate::util::storage::save_to_local_storage_string("bgi", "".to_string());
                        },
                    }
                    myw::Gap { w: "8" }
                    input {
                        class: "myw-input",
                        r#type: "text",
                        style: "vertical-align: top;{border_style} {bg_tran}{font_color}",
                        onchange: move |event| {
                            let regex = Regex::new(
                                    r"^#([A-Fa-f0-9]{6}|[A-Fa-f0-9]{3})$|^rgb\(\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*\d{1,3}\s*\)$|^rgba\(\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*\d{1,3}\s*,\s*(0|1|0?\.\d+)\s*\)$",
                                )
                                .unwrap();
                            let is_color = regex.is_match(event.value().trim());
                            if is_color {
                                let mut color = consume_context::<Signal<Background>>();
                                color.write().color = event.value().clone();
                                crate::util::storage::save_to_local_storage_string(
                                    "bg",
                                    event.value().clone(),
                                );
                                let mut color = consume_context::<Signal<BackgroundColor>>();
                                color.write().base64 = "".to_string();
                                crate::util::storage::save_to_local_storage_string("bgi", "".to_string());
                            }
                        },
                    }
                    myw::Gap { w: "2" }
                    "#000000"
                }
                myw::Gap { h: "8" }
                p { class: "pr",
                    span { style: "display: inline-block; transform: translateY(8px)",
                        "定义背景"
                    }
                    myw::Gap { w: "8" }
                    input {
                        r#type: "file",
                        accept: "image/jpeg,image/png,image/gif,image/webp,image/svg+xml",
                        class: "myw-input pa",
                        style: "left: 40; top: 0; width: 80px; overflow: hidden; z-index: 1; opacity: 0",
                        placeholder: "选择",
                        id: "customFile",
                        onchange: move |event| async move {
                            if let Some(file_engine) = &event.files() {
                                let selected_files = file_engine.files();
                                for file_name in selected_files {
                                    let file_name_clone = file_name.clone();
                                    if let Some(file_content) = file_engine.read_file(&file_name).await {
                                        web_sys::console::log_1(&file_name.into());
                                        let mut messages = consume_context::<
                                            Signal<Vec<myw::MessageItem>>,
                                        >();
                                        let path = Path::new(&file_name_clone);
                                        if let Some(extension) = path.extension() {
                                            if let Some(ext_str) = extension.to_str() {
                                                web_sys::console::log_1(
                                                    &format!(
                                                        "文件名: {}, 后缀: {}",
                                                        file_name_clone,
                                                        ext_str,
                                                    )
                                                        .into(),
                                                );
                                                messages
                                                    .write()
                                                    .push(myw::MessageItem {
                                                        t: myw::MessageType::INFO,
                                                        m: ext_str.into(),
                                                        pin: false,
                                                    });
                                                if ext_str == "png".to_string()
                                                    || ext_str == "jpg".to_string()
                                                    || ext_str == "jpeg".to_string()
                                                    || ext_str == "gif".to_string()
                                                {
                                                    use base64::Engine;
                                                    use base64::engine::general_purpose::STANDARD;
                                                    let base64_string = STANDARD.encode(&file_content);
                                                    let data_url = format!(
                                                        "data:image/{};base64,{}",
                                                        ext_str,
                                                        base64_string,
                                                    );
                                                    web_sys::console::log_1(
                                                        &format!("Base64 数据长度: {}", base64_string.len())
                                                            .into(),
                                                    );
                                                    messages
                                                        .write()
                                                        .push(myw::MessageItem {
                                                            t: myw::MessageType::INFO,
                                                            m: format!(
                                                                "成功转换 {} 为 Base64，数据长度: {}",
                                                                file_name_clone,
                                                                base64_string.len(),
                                                            ),
                                                            pin: false,
                                                        });
                                                    let mut base = consume_context::<Signal<BackgroundColor>>();
                                                    base.write().base64 = data_url.clone();
                                                    let mut color = consume_context::<Signal<Background>>();
                                                    color.write().color = "".to_string();
                                                    crate::util::storage::save_to_local_storage_string(
                                                        "bgi",
                                                        data_url.clone(),
                                                    );
                                                    crate::util::storage::save_to_local_storage_string(
                                                        "bg",
                                                        "#000".to_string(),
                                                    );
                                                } else {
                                                    messages
                                                        .write()
                                                        .push(myw::MessageItem {
                                                            t: myw::MessageType::ERROR,
                                                            m: "请选择png、jpg、jpeg、gif文件".to_string(),
                                                            pin: false,
                                                        });
                                                }
                                            }
                                        } else {
                                            messages
                                                .write()
                                                .push(myw::MessageItem {
                                                    t: myw::MessageType::INFO,
                                                    m: "当前文件未获取到正确的文件名".to_string(),
                                                    pin: false,
                                                });
                                        }
                                    }
                                }
                            }
                        },
                    }
                    label { r#for: "customFile",
                        myw::Button { stop: false, "选择图片" }
                    }
                    if platform() == "ios".to_string() {
                        span {
                                style: "display: inline-block;transform: translateY(6px); margin-left: 8px",
                                "请不要使用相机选取图片"
                        }
                    }
                }
                myw::Gap { h: "8" }
                myw::Button {
                    onclick: || {
                        let mut color = consume_context::<Signal<Background>>();
                        color.write().color = "".to_string();
                        let mut color = consume_context::<Signal<BackgroundColor>>();
                        color.write().base64 = "".to_string();
                        let mut color = consume_context::<Signal<Color>>();
                        color.write().color = "".to_string();
                        crate::util::storage::save_to_local_storage_string("bg","".to_string(),);
                        crate::util::storage::save_to_local_storage_string("bgi","".to_string(),);
                        crate::util::storage::save_to_local_storage_string("color","".to_string(),);
                    },
                    "恢复默认"
                }
            }
        }
    }
}
