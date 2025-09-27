use crate::{app::invoke, book::models::ChangeLocalBook, myw};
use book_models::{self, convert_to_fonts, Font, ResCom, YiwenReadOutput};
use dioxus::{
    html::{div, u::line_height},
    prelude::*,
};
use gloo_events::EventListener;
use gloo_timers::callback::Timeout;
use serde_json::Value;
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{JsCast, JsValue};
use web_sys::window;

#[component]
pub fn I(
    is_book_list: ReadOnlySignal<bool>,
    back_click: EventHandler<bool>,
    resize_change: EventHandler<bool>,
    // force_rerender: ReadOnlySignal<i32>, // 新增参数
    select_book: ReadOnlySignal<crate::book::models::Book>,
    change_local_book: EventHandler<ChangeLocalBook>,
) -> Element {
    // let force_rerender_val = force_rerender(); // 读取信号值以建立依赖
    let display_style = if is_book_list() { "" } else { "" };
    let mut element = use_signal(|| None::<Rc<MountedData>>);
    let mut element_size = use_signal(|| (0.0, 0.0));

    let mut font_start_line_index = use_signal(|| 0);
    let mut font_start_font_index = use_signal(|| 0);
    let mut font_end_line_index = use_signal(|| 0);
    let mut font_end_font_index = use_signal(|| 0);

    let font_height: Signal<u64> = use_signal(
        || {
            let ret = match crate::util::storage::load_from_local_storage_u64("font_size") {
                Ok(ret) => ret,
                Err(_) => Some(24),
            };
            match ret {
                Some(ret) => ret + 6,
                None => 24 + 6,
            }
        }, // 12
    );
    let font_width: Signal<u64> = use_signal(|| {
        let ret = match crate::util::storage::load_from_local_storage_u64("font_size") {
            Ok(ret) => ret,
            Err(_) => Some(24),
        };
        match ret {
            Some(ret) => ret / 2,
            None => 24 / 2,
        }
    });
    let mut book_vec: Signal<Vec<Font>> = use_signal(|| vec![]);
    let mut count = use_signal(|| 0);

    let mut row_size: Signal<u64> = use_signal(|| 0);
    let mut font_size: Signal<u64> = use_signal(|| 0);

    // 使用 context 来获取消息信号
    let mut messages = consume_context::<Signal<Vec<myw::MessageItem>>>();

    // 创建一个专门用于重新计算布局的函数
    let recalculate_layout = {
        let mut element_size = element_size.to_owned(); // 改为 mut
        let font_height = font_height.to_owned();
        let font_width = font_width.to_owned();

        // let messages = messages.to_owned();

        move |mounted: Rc<MountedData>| {
            let mut element_size = element_size.to_owned(); // 改为 mut
            let font_height = font_height.to_owned();
            let font_width = font_width.to_owned();

            // let messages = messages.to_owned();

            spawn(async move {
                // let messages = messages.to_owned();
                match mounted.get_client_rect().await {
                    Ok(rect) => {
                        let width = rect.width();
                        let height = rect.height();
                        element_size.write().0 = width;
                        element_size.write().1 = height;

                        web_sys::console::log_1(&format!("元素尺寸: {}x{}", width, height).into());

                        let area = book_models::BookReadWorld {
                            div_height: height as u64,
                            div_width: width as u64,
                            font_height: font_height() as u64,
                            font_width: font_width() as u64,
                        };
                        let book_models::BookRectangle { height, width } =
                            area.get_book_rectangle();
                        // let vec = area.get_book_arr();
                        // book_vec.set(vec);
                        row_size.set(height);
                        font_size.set(width);
                        let a = super::models::BookParams {
                            line_index: select_book.read().line_index,
                            row_index: select_book.read().font_index,
                            line_size: height,
                            row_size: width,
                            direction: String::from(""),
                            path: select_book.read().path.clone(),
                            name: select_book.read().name.clone(),
                        };
                        let args = serde_wasm_bindgen::to_value(&a).unwrap();
                        let js_value: JsValue = invoke("get_book_show", args).await;
                        // 使用 serde_wasm_bindgen 转换
                        let new_msg: ResCom<Vec<Vec<YiwenReadOutput>>> =
                            serde_wasm_bindgen::from_value(js_value)
                                .expect("Failed to convert JsValue to Rust type");
                        if (new_msg.success) {
                            let arr = new_msg.res;
                            let vec = convert_to_fonts(arr);
                            if let Some(first_element) = vec.first() {
                                change_local_book.call(ChangeLocalBook {
                                    row_index: first_element.row_index,
                                    font_index: first_element.font_index,
                                })
                            }
                            if let Some(font) = vec.first() {
                                font_start_line_index.set(font.row_index);
                                font_start_font_index.set(font.font_index);
                            }
                            if let Some(font) = vec.last() {
                                font_end_line_index.set(font.row_index);
                                font_end_font_index.set(font.font_index);
                            }

                            book_vec.set(vec);
                        } else {
                            messages.write().push(myw::MessageItem {
                                t: myw::MessageType::WARNING,
                                m: new_msg.message,
                                pin: false,
                            });
                        }
                    }

                    Err(e) => {
                        eprintln!("获取元素尺寸失败: {:?}", e);
                    }
                }
            });
        }
    };

    // 在 use_future 中设置事件监听器
    use_future(move || {
        // let force_rerender_val = force_rerender(); // 读取信号值以建立依赖
        let element = element.to_owned();
        let recalculate_layout = recalculate_layout.clone();

        async move {
            let window = window().expect("no global window exists");

            // 初始计算（如果有 mounted 元素）
            if let Some(mounted) = element() {
                recalculate_layout(mounted.clone());
            }
            let timeout: Rc<RefCell<Option<Timeout>>> = Rc::new(RefCell::new(None));
            // 添加 resize 事件监听
            let _listener = EventListener::new(&window, "resize", move |_| {
                web_sys::console::log_1(&"RESIZE EVENT TRIGGERED".into());

                // 清除之前的超时
                if let Some(t) = timeout.borrow_mut().take() {
                    t.cancel();
                }

                // 设置新的超时
                let timeout_clone = timeout.clone();
                *timeout_clone.borrow_mut() = Some(Timeout::new(500, move || {
                    // 这里执行防抖后的操作
                    count += 1;
                    resize_change.call(true);
                }));
                // resize_change.call(true);
                // if let Some(mounted) = element() {
                //     recalculate_layout(mounted.clone());
                // }
            });

            // 保持 Future 存活
            std::future::pending::<()>().await
        }
    });
    let up_click = move || {
        web_sys::console::log_1(&"up click ".into());
        spawn(async move {
            let a = super::models::BookParams {
                line_index: select_book.read().line_index,
                row_index: select_book.read().font_index,
                line_size: row_size(),
                row_size: font_size(),
                direction: String::from("up"),
                path: select_book.read().path.clone(),
                name: select_book.read().name.clone(),
            };
            let args = serde_wasm_bindgen::to_value(&a).unwrap();
            let js_value: JsValue = invoke("get_book_show", args).await;
            // 使用 serde_wasm_bindgen 转换
            let new_msg: ResCom<Vec<Vec<YiwenReadOutput>>> =
                serde_wasm_bindgen::from_value(js_value)
                    .expect("Failed to convert JsValue to Rust type");
            if new_msg.success {
                let arr = new_msg.res;
                let vec = convert_to_fonts(arr);
                if let Some(first_element) = vec.first() {
                    change_local_book.call(ChangeLocalBook {
                        row_index: first_element.row_index,
                        font_index: first_element.font_index,
                    })
                }
                if let Some(font) = vec.first() {
                    font_start_line_index.set(font.row_index);
                    font_start_font_index.set(font.font_index);
                }
                if let Some(font) = vec.last() {
                    font_end_line_index.set(font.row_index);
                    font_end_font_index.set(font.font_index);
                }
                book_vec.set(vec);
            } else {
                messages.write().push(myw::MessageItem {
                    t: myw::MessageType::WARNING,
                    m: new_msg.message,
                    pin: false,
                });
            }
        });
    };
    let down_click = {
        let row_size = row_size.to_owned();
        let font_size = font_size.to_owned();
        let select_book = select_book.to_owned();
        let change_local_book = change_local_book.to_owned();

        move || {
            web_sys::console::log_1(&"down click ".into());

            // 不需要 mut，直接克隆

            let row_size_clone = row_size.to_owned();
            let font_size_clone = font_size.to_owned();
            let select_book_clone = select_book.to_owned();
            let change_local_book_clone = change_local_book.to_owned();

            spawn(async move {
                let last_font = book_vec.read().last().cloned();

                if let Some(last_font) = last_font {
                    // messages.write().push(myw::MessageItem {
                    //     t: myw::MessageType::WARNING,
                    //     m: format!("{} - {}", last_font.row_index, last_font.font_index),
                    //     pin: false,
                    // });
                    let a = super::models::BookParams {
                        line_index: last_font.row_index,
                        row_index: last_font.font_index,
                        line_size: row_size_clone(),
                        row_size: font_size_clone(),
                        direction: String::from("down"),
                        path: select_book_clone.read().path.clone(),
                        name: select_book_clone.read().name.clone(),
                    };

                    let args = serde_wasm_bindgen::to_value(&a).unwrap();
                    let js_value: JsValue = invoke("get_book_show", args).await;

                    let new_msg: ResCom<Vec<Vec<YiwenReadOutput>>> =
                        serde_wasm_bindgen::from_value(js_value)
                            .expect("Failed to convert JsValue to Rust type");

                    if new_msg.success {
                        let vec = convert_to_fonts(new_msg.res);

                        if let Some(first_element) = vec.first() {
                            // messages.write().push(myw::MessageItem {
                            //     t: myw::MessageType::WARNING,
                            //     m: format!(
                            //         "后端 {} - {}",
                            //         first_element.row_index, first_element.font_index
                            //     ),
                            //     pin: false,
                            // });
                            change_local_book_clone.call(ChangeLocalBook {
                                row_index: first_element.row_index,
                                font_index: first_element.font_index,
                            });
                        }
                        if let Some(font) = vec.first() {
                            font_start_line_index.set(font.row_index);
                            font_start_font_index.set(font.font_index);
                        }
                        if let Some(font) = vec.last() {
                            font_end_line_index.set(font.row_index);
                            font_end_font_index.set(font.font_index);
                        }
                        // messages.write().push(myw::MessageItem {
                        //     t: myw::MessageType::WARNING,
                        //     m: format!(
                        //         "这里执行了 {} - {}",
                        //         last_font.row_index, last_font.font_index
                        //     ),
                        //     pin: false,
                        // });
                        book_vec.set(vec);
                    } else {
                        messages.write().push(myw::MessageItem {
                            t: myw::MessageType::WARNING,
                            m: new_msg.message,
                            pin: false,
                        });
                    }
                }
            });
        }
    };
    // let mut font_start_line_index = use_signal(|| 0);
    // let mut font_start_font_index = use_signal(|| 0);
    // let mut font_end_line_index = use_signal(|| 0);
    // let mut font_end_font_index = use_signal(|| 0);
    rsx! {
        div {
            style: "height: 100%; {display_style}; font-size: 0;text-align: center;",
            class: "pr",
            onmounted: move |data: Event<MountedData>| {
                let mounted_data = data.data().clone();
                recalculate_layout(mounted_data.clone());
            },

            div {
                style: "position: fixed; left: 60px; top: 0; font-size: 12px;cursor: move;pointer-events: none",
                "data-tauri-drag-region": "true",
                p {
                    span { "首字下标{font_start_line_index}/{font_start_font_index}" }
                }
                p {
                    span { "尾字下标{font_end_line_index}/{font_end_font_index}" }
                }
            }

            div {
                class: "pa",
                style: "left: 0; top: 0; width: 100%; height: 100%;opacity: .5;",
                div { style: "height: 50%; ", onclick: move |_| up_click() }
                div { style: "height: 50%; ", onclick: move |_| down_click() }

            }
            div { style: "display:hidden" }


            div { style: "display: inline-block; position: fixed; left: 0; top: 0; overflow: overlay ",
                myw::Button { onclick: move |_| back_click.call(true),
                    myw::icon::Left {}
                    "返回"
                }
            }
            // for font in book_vec.read().iter() {
            //     div {
            //         key: "{font.key}",
            //         style: "display: inline-block; height: 24px; width: 24px;overflow: hidden",
            //         "{font.font}"
            //     }
            // }
            // 预先获取所有字体数据


            for (index , font) in book_vec.read().iter().enumerate() {
                {
                    let font_2: u64 = font_width() * 2;
                    let font_txt: u64 = font_width() * 2;
                    let line_height_inner: u64 = font_width() * 2 + 6;
                    let width_style = if font.is_full {
                        format!("{font_2}px")
                    } else if index == 0 {
                        format!("{font_width}px")
                    } else {
                        let prev_is_full = book_vec.read()[index - 1].is_full;
                        if prev_is_full { "0px".to_string() } else { format!("{font_width}px") }
                    };
                    rsx! {
                        div {
                            key: "{font.key}",
                            style: "display: inline-block; height: {line_height_inner}px; line-height: {line_height_inner}px;width: {width_style};
                                                                                overflow: hidden; margin: 0px; padding: 0px; font-size: {font_txt}px;
                                                                                box-sizing: border-box;  text-align: center;
                                                                                ",
                            title: "{font.key}",
                            "{font.font}"
                        }
                    }
                }
            }


        }
    }
}
