use std::path::PathBuf;
use std::{fmt::format, fs};
use tauri::path::BaseDirectory;
use tauri::{plugin, AppHandle, Emitter, Manager};
use yiwen_common::my_enum::{Direction, ResCom};
use yiwen_read::{input::InputValue, layout::get_layout_font_core, output::YiwenReadOutput};
pub mod tauri_app;
pub mod yiwen_common;
pub mod yiwen_read;

#[derive(Clone, serde::Serialize)]
struct Payload {
    args: Vec<String>,
    cwd: String,
}

// #[

// ]
// fn read_text(app: AppHandle, name: &str) -> String {
//     let mut text = name.to_string();
//     println!("text: {}", text);
//     use tauri_plugin_dialog::DialogExt;
//     println!("this is run ");
//     let file_path = app.dialog().file().blocking_pick_file();
//     let ret = match file_path {
//         None => "".to_string(),
//         Some(path) => {
//             path.to_string()
//         }
//     };
//     // println!("ret  {}", ret);
//     let txt = match fs::read_to_string(ret) {
//         Ok(content) => {
//             // println!("文件内容：\n{}", content);
//             content
//         },
//         Err(error) => {
//             eprintln!("读取文件时发生错误: {}", error);
//             String::from("")
//         }
//     };
//     txt
// }
//
#[cfg(any(
    windows,
    target_os = "macos",
    target_os = "linux",
    not(any(target_os = "android", target_os = "ios")) // 显式排除移动端
))]
#[tauri::command]
fn minimize_window(window: tauri::Window) -> Result<(), String> {
    window.minimize().map_err(|e| e.to_string())?;
    Ok(())
}
#[cfg(any(
    windows,
    target_os = "macos",
    target_os = "linux",
    not(any(target_os = "android", target_os = "ios")) // 显式排除移动端
))]
#[tauri::command]
fn maximize_window(window: tauri::Window) -> Result<(), String> {
    if let Ok(is_maximized) = window.is_maximized() {
        if is_maximized {
            window.unmaximize().map_err(|e| e.to_string())?;
        } else {
            window.maximize().map_err(|e: tauri::Error| e.to_string())?;
        }
    }
    Ok(())
}
#[tauri::command]
fn close_window(app_handle: AppHandle, window: tauri::Window) -> Result<(), String> {
    // 根据平台执行不同的操作
    #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
    {
        window.close().map_err(|e| e.to_string())?;
        Ok(())
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        app_handle.exit(0);
        Ok(())
    }
}
#[tauri::command]
fn platform(app_handle: AppHandle, window: tauri::Window) -> String {
    #[cfg(target_os = "android")]
    return "android".to_string();

    #[cfg(target_os = "ios")]
    return "ios".to_string();

    #[cfg(target_os = "windows")]
    return "windows".to_string();

    #[cfg(target_os = "macos")]
    return "macos".to_string();

    #[cfg(target_os = "linux")]
    return "linux".to_string();

    "".to_string()
}

#[tauri::command]
fn get_book_show(
    app: AppHandle, // 最后一个字对应的行号
    // 这本书对应的电脑的路径
    path: String,
    // 方向，是向上翻页，还是向下翻页。
    direction: String,
    line_size: usize,
    row_size: usize,
    line_index: usize,
    row_index: usize,
) -> ResCom<Vec<Vec<YiwenReadOutput>>> {
    println!("这是前端传过来的value的内容：{line_size}, {row_size}, {line_index}, {row_index}, {path}, {direction}");
    let input = InputValue {
        line_size,
        row_size,
        line_index,
        row_index,
        path,
        direction: match direction.as_str() {
            "" => Direction::None,
            "down" => Direction::Down,
            "up" => Direction::Up,
            _ => Direction::Err,
        },
    };
    println!("{:?}", input);
    let ret = get_layout_font_core(&input, app);
    let mut ret_r: Vec<Vec<YiwenReadOutput>> = vec![];
    match ret {
        Ok(ret) => ret_r = ret,
        Err(err) => {
            let vec: Vec<Vec<YiwenReadOutput>> = vec![];
            return ResCom::error(vec, err);
        }
    }
    // let res = serde_json::to_value(&ret_r).unwrap();
    // res.to_string()
    ResCom::success(ret_r)
}

// use tauri::{plugin, AppHandle};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
async fn tauri_app_dialog_open(app: tauri::AppHandle) -> Result<String, String> {
    // 使用异步版本而不是阻塞版
    let dialog = app.dialog();

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        match dialog
            .file()
            .add_filter("请选择txt文件", &["txt"])
            .blocking_pick_file()
        {
            Some(path) => Ok(path.to_string()),
            None => Err("用户取消了选择".to_string()),
        }
    }
    #[cfg(any(target_os = "ios"))]
    {
        match dialog
            .file()
                //  .add_filter("文本文件", &[".text"])
            .blocking_pick_file()
        {
            Some(path) => {
                use std::fs::File;
                use std::io::Read;
                use std::io::Write;
                println!("path:{}", path); // 这里应该能拿到中文
                let path: String = path.to_string();
                let path_for_end: String = path.to_string();
                let mut path_copy = path.clone();
                let path = std::path::Path::new(&path_copy);
                println!("path:{}", path_copy); // 这里应该能拿到中文
                if let Some(filename_osstr) = path.file_name() {
                    if let Some(filename_str) = filename_osstr.to_str() {
                        println!("文件名: {}", filename_str); // 这里应该能拿到中文
                        path_copy = filename_str.to_string();
                        use urlencoding::decode;
                        let s = decode(&path_copy).unwrap();
                        path_copy = s.to_string();

                        // 获取到了真实的路径
                        let file_name = path_copy.clone();
                        let private_path = app.path().app_data_dir().map_err(|e| e.to_string())?;
                        let app_path = private_path.to_str().ok_or("Invalid UTF-8")?.to_string();
                        let path_str = path_for_end.strip_prefix("file://").unwrap_or(&path_for_end);
                        let decoded_path = decode(path_str).unwrap();
                        let mut source_file: std::fs::File  = File::open(std::path::Path::new(decoded_path.as_ref())).unwrap();
                         // 1. 去掉 "file://" 前缀
                        let target_path = std::path::PathBuf::from(&app_path).join(&file_name);
                        println!(
                            "this is full path : {}",
                            target_path.to_string_lossy().into_owned()
                        );
                        // 2. 确保应用私有目录存在
                        std::fs::create_dir_all(&app_path)
                            .map_err(|e| format!("Failed to create app directory '{}': {}", app_path, e))?;
                        // 3. 读取源文件的内容到内存缓冲区
                        let mut buffer = Vec::new();
                        source_file
                            .read_to_end(&mut buffer)
                            .map_err(|e| format!("Failed to read from source file: {}", e))?;
                        // 4. 创建目标文件并写入内容
                        let mut dest_file = match std::fs::File::create(&target_path) {
                            Ok(dest_file) => {
                                println!("写入文件成功");
                                dest_file
                            }
                            Err(_) => {
                                println!("写入文件失败成功");
                                return Err("写入文件失败".to_string());
                            }
                        };
                        dest_file.write_all(&buffer).map_err(|e| {
                            format!(
                                "Failed to write to destination file '{:?}': {}",
                                target_path, e
                            )
                        })?;


                    }
                }
                Ok(path_copy)
            },
            None => Err("用户取消了选择".to_string()),
        }
    }
    #[cfg(any(target_os = "android"))]
    {
        use std::fs::File;
        use std::io::Read;
        use std::io::Write;
        use tauri_plugin_android_fs::AndroidFsExt as _;
        use tauri_plugin_android_fs::FileUri;
        let api = app.android_fs();
        let selected_file: tauri_plugin_android_fs::Result<
            Option<tauri_plugin_android_fs::FileUri>,
        > = api.file_picker().pick_file(
            None,     // Initial location
            &["*/*"], // Target MIME types
        );
        let file_op = match selected_file {
            Ok(file) => file,
            Err(_) => return Err("用户取消了选择".to_string()),
        };
        let file_uri: tauri_plugin_android_fs::FileUri = match file_op {
            Some(file_uri) => {
                // 获取到应用的私有文件夹。
                let private_path = app.path().app_data_dir().map_err(|e| e.to_string())?;
                let app_path = private_path.to_str().ok_or("Invalid UTF-8")?.to_string();
                // let target_path = std::path::PathBuf::from(&app_path).join(&file_name);
                // 将获取到的文件写入到这个文件夹
                // return Ok(app_path);
                let file_name = api.get_name(&file_uri);
                let file_name: String = match file_name {
                    Ok(file_name) => file_name,
                    Err(_) => "".to_string(),
                };
                // let file: std::fs::File = api.open_file_writable(&file_uri)?;
                // 打开源文件用于读取
                let mut source_file: std::fs::File = api
                    .open_file_readable(&file_uri)
                    .map_err(|e| format!("Failed to open source file for reading: {}", e))?;
                // 1. 构建目标文件的完整路径
                let target_path = std::path::PathBuf::from(&app_path).join(&file_name);
                println!(
                    "this is full path : {}",
                    target_path.to_string_lossy().into_owned()
                );
                // 2. 确保应用私有目录存在
                std::fs::create_dir_all(&app_path)
                    .map_err(|e| format!("Failed to create app directory '{}': {}", app_path, e))?;
                // 3. 读取源文件的内容到内存缓冲区
                let mut buffer = Vec::new();
                source_file
                    .read_to_end(&mut buffer)
                    .map_err(|e| format!("Failed to read from source file: {}", e))?;
                // 4. 创建目标文件并写入内容
                let mut dest_file = match std::fs::File::create(&target_path) {
                    Ok(dest_file) => {
                        println!("写入文件成功");
                        dest_file
                    }
                    Err(_) => {
                        println!("写入文件失败成功");
                        return Err("写入文件失败".to_string());
                    }
                };
                dest_file.write_all(&buffer).map_err(|e| {
                    format!(
                        "Failed to write to destination file '{:?}': {}",
                        target_path, e
                    )
                })?;

                return Ok(file_name);
            }
            None => return Err("用户取消了选择".to_string()),
        };
    }
}

fn count_lines(file_path: String) -> Result<u64, String> {
    use std::fs::File;
    use std::io::{BufRead, BufReader};

    // 打开文件
    let file = File::open(&file_path).map_err(|e| e.to_string())?;
    let reader = BufReader::new(file);

    // 统计行数
    let mut line_count = 0;
    for line in reader.lines() {
        let _ = line.map_err(|e| e.to_string())?; // 检查读取错误
        line_count += 1;
    }

    Ok(line_count)
}
#[tauri::command]
fn count_lines_txt(app: tauri::AppHandle, file_path: String) -> u64 {
    let mut file_path  = file_path.to_string();
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        file_path = get_app_path(app, &file_path);
    }
    let count = count_lines(file_path);

    match count {
        Ok(count) => count,
        Err(_) => 0,
    }
}

fn get_app_path(app: AppHandle, file_name: &String) -> String {
        let private_path = app.path().app_data_dir().map_err(|e| e.to_string());
        let private_path = match private_path {
            Ok(private_path) => private_path,
            Err(_) => return "".to_string()
        };
        let app_path = private_path.to_str().ok_or("Invalid UTF-8");
        let app_path = match app_path {
            Ok(app_path) => app_path.to_string(),
            Err(_)  =>  "".to_string()
        };

        let target_path = std::path::PathBuf::from(&app_path).join(file_name);
        target_path.to_string_lossy().into_owned()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default().plugin(tauri_plugin_fs::init());

    // 仅在非安卓平台添加 single_instance 插件
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            println!("{}, {argv:?}, {cwd}", app.package_info().name);
            app.emit("single-instance", Payload { args: argv, cwd })
                .unwrap();
        }));
    }

    // 安卓平台特定插件：仅当目标系统是安卓时才添加
    #[cfg(target_os = "android")]
    {
        builder = builder.plugin(tauri_plugin_android_fs::init());
    }

    builder
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            get_book_show,
            tauri_app_dialog_open,
            #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
            minimize_window,
            #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
            maximize_window,
            close_window,
            count_lines_txt,
            platform
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
