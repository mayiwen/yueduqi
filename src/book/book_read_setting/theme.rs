//// 设置界面主题设置 src\book\book_read_setting\theme.rs
use crate::myw::{self, Background, BackgroundColor, Color};
use base64::encode;
use dioxus::{html::FileData, prelude::*};
use regex::Regex;
use std::path::Path;
#[component]
pub fn I(
     close_setting: EventHandler<bool>,
) -> Element {
    let close_setting = close_setting.clone();
    let mut color = consume_context::<Signal<Color>>();
    let mut bg = consume_context::<Signal<Background>>();
    let mut bgi = consume_context::<Signal<BackgroundColor>>();
    let mut border_style = use_memo(move || {
        if color.read().color.len() > 0 {
            format!("1px solid {}", color.read().color)
        } else {
            "1px solid var(--myw-border)".to_string()
        }
    });
    let mut back_style = use_memo(move || {
        // if bg.read().color.len() > 0 || bgi.read().base64.len() > 0 {
        //     format!(
        //         r#"background-image: url({});background-color: {}; background-size: cover;"#,
        //         bgi.read().base64,
        //         bg.read().color
        //     )
        // } else {
        //     "background-color: var(--myw-bc);".to_string()
        // }
        "".to_string()
    });
    let mut bg_tran = "".to_string();
    let mut font_color = "".to_string();
    let mut platform: Signal<String> = use_signal(|| "".to_string());
    if color.read().color.len() > 0 {
        font_color = format!("color: {};", color.read().color);
    }


    if bg.read().color.len() > 0 || bgi.read().base64.len() > 0 {
        bg_tran = "background-color: transparent;".to_string();
    } else {
    }
    let img_error = move || {
        spawn(async move {
            let mut messages = consume_context::<Signal<Vec<myw::MessageItem>>>();
            messages.write().push(myw::MessageItem {
                t: myw::MessageType::INFO,
                m: "图片操作失败".to_string(),
                pin: false,
            });
        });
    };

    let upload_files = move |files: Vec<FileData>| async move {
        for file in files {
            let file_path = file.path();
            if let Some(extension) = file_path.extension() {
                if let Some(ext_str) = extension.to_str() {
                    web_sys::console::log_1(&format!("bytes: {:?} ", ext_str).into(),);
                        if ext_str.to_lowercase() == "png".to_string()
                        || ext_str.to_lowercase() == "jpg".to_string()
                        || ext_str.to_lowercase() == "jpeg".to_string()
                        || ext_str.to_lowercase() == "gif".to_string()
                        || ext_str.to_lowercase() == "webp".to_string()
                        {
                            if let Ok(bytes) = file.read_bytes().await {
                                // 将bytes转换为Vec<u8>以便进行base64编码
                                // let bytes_vec: Vec<u8> = bytes.to_vec();
                                use base64::Engine;
                                use base64::engine::general_purpose::STANDARD;
                                let data_url = STANDARD.encode(&bytes);  // 直接使用bytes，因为Bytes类型AsRef<[u8]>
                                let data_url = format!("data:image/{};base64,{}",ext_str, data_url);
                                // web_sys::console::log_1(&format!("bytes: {:?} ", data_url).into(),);
                                let mut base = consume_context::<Signal<BackgroundColor>>();
                                base.write().base64 = data_url.clone();
                                let mut color = consume_context::<Signal<Background>>();
                                color.write().color = "#000".to_string();
                                crate::util::storage::save_to_local_storage_string(
                                    "bgi",
                                    data_url.clone(),
                                );
                                crate::util::storage::save_to_local_storage_string(
                                    "bg",
                                    "#000".to_string(),
                                );
                              
                                
                            }else {img_error()}
                        }else {img_error()}
                }else {img_error()}
            } else {img_error()}
        }
    };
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
            div { style: "position: fixed; top: 60px; left: 3px; height: 230px; width: calc(100% - 6px);{back_style}",
                myw::Gap { h: "8" }
                p {
                    "字体颜色"
                    myw::Gap { w: "8" }
                    input {
                        class: "myw-input",
                        r#type: "color",
                        style: "width: 50px; {bg_tran}",
                        value: "#999998",
                        border: border_style.read().clone(),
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
                        style: "vertical-align: top; {bg_tran}{font_color}",
                        border: border_style.read().clone(),
                        value: "",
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
                        style: "width: 50px; {bg_tran}",
                        value: "#999998",
                        border: border_style.read().clone(),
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
                        value: "",
                        style: "vertical-align: top; {bg_tran}{font_color}",
                        border: border_style.read().clone(),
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
                        onchange: move |evt| async move {
                            upload_files(evt.files()).await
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
                    onclick: move || {
                        let mut color = consume_context::<Signal<Background>>();
                        // color.write().color = "".to_string();
                        *color.write() = Background { color: "".to_string() };
                        let mut color = consume_context::<Signal<BackgroundColor>>();
                        // color.write().base64 = "".to_string();
                        *color.write() = BackgroundColor {base64: "".to_string()};
                        let mut color = consume_context::<Signal<Color>>();
                        *color.write() = Color { color: "".to_string() };
                        crate::util::storage::save_to_local_storage_string("bg","".to_string(),);
                        crate::util::storage::save_to_local_storage_string("bgi","".to_string(),);
                        crate::util::storage::save_to_local_storage_string("color","".to_string(),);
                        close_setting.call(true);
                    },
                    "恢复默认"
                }
            }
        }
    }
}


fn file_to_base64<P: AsRef<Path>>(path: P) -> Result<String, Box<dyn std::error::Error>> {
    use std::fs::File;
    use std::io::Read;
    use std::path::Path;
    use base64::prelude::*;
    println!("执行了1");
    // 检查文件是否存在且是文件（不是目录）
    let path_ref = path.as_ref();
    if !path_ref.exists() {
        println!("执行了21");
        return Err(format!("文件不存在: {}", path_ref.display()).into());
    }
    if !path_ref.is_file() {
        println!("执行了22");
        return Err(format!("路径不是文件: {}", path_ref.display()).into());
    }
    
    let mut file = std::fs::File::open(path)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    println!("执行了3");
    Ok(BASE64_STANDARD.encode(&buffer))
}