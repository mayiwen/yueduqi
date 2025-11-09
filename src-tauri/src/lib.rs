
//// src-tauri\src\lib.rs 不同操作系统入口，与操作系统兼容处理 选择文件
use book_models::{extract_file_name, BookChapterData, StringError};
use std::fs;
use tauri::{AppHandle, Emitter, Manager};
use yiwen_common::my_enum::{Direction, ResCom};
use yiwen_read::{input::InputValue, layout::get_layout_font_core, output::YiwenReadOutput};
pub mod yiwen_common;
pub mod yiwen_read;
use tauri_plugin_opener::OpenerExt;


#[derive(Clone, serde::Serialize)]
struct Payload {
    args: Vec<String>,
    cwd: String,
}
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
fn platform() -> String {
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
fn version(app_handle: AppHandle) -> String {
    app_handle.package_info().version.to_string()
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
    let ret = get_layout_font_core(&input, app);
    let mut ret_r: Vec<Vec<YiwenReadOutput>> = vec![];
    match ret {
        Ok(ret) => ret_r = ret,
        Err(err) => {
            let vec: Vec<Vec<YiwenReadOutput>> = vec![];
            return ResCom::error(vec, err);
        }
    }
    ResCom::success(ret_r)
}
use crate::yiwen_read::layout::read_with_mmap_chapter;
use tauri_plugin_dialog::DialogExt;
#[tauri::command]
async fn tauri_app_dialog_open(app: tauri::AppHandle) -> StringError {
    let dialog = app.dialog();
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        match dialog
            .file()
            .add_filter("请选择txt文件", &["txt"])
            .blocking_pick_file()
        {
            Some(path) => {
                let path = clone_file_to_app_path(path.to_string(), app);
                match path {
                    Ok(path) => {
                        return StringError {
                            string: path,
                            err: "".to_string(),
                        }
                    }
                    Err(e) => {
                        return StringError {
                            string: "".to_string(),
                            err: e,
                        }
                    }
                }
            }
            None => {
                return StringError {
                    string: "".to_string(),
                    err: "取消了选择".to_string(),
                }
            }
        }
    }
    #[cfg(any(target_os = "ios"))]
    {
        match dialog.file().blocking_pick_file() {
            Some(path) => {
                use std::fs::File;
                use std::io::Read;
                use std::io::Write;
                let path: String = path.to_string();
                let path_for_end: String = path.to_string();
                let mut path_copy = path.clone();
                let path = std::path::Path::new(&path_copy);
                let extension = path.extension();
                let extension = match extension {
                    Some(name) => match name.to_str() {
                        Some(name) => name.to_string(),
                        None => {
                            return StringError {
                                string: "".to_string(),
                                err: "请选择txt文件".to_string(),
                            }
                        }
                    },
                    None => {
                        return StringError {
                            string: "".to_string(),
                            err: "请选择txt文件".to_string(),
                        }
                    }
                };
                if extension != "txt" {
                    return StringError {
                        string: "".to_string(),
                        err: "请选择txt文件".to_string(),
                    };
                }
                if let Some(filename_osstr) = path.file_name() {
                    if let Some(filename_str) = filename_osstr.to_str() {
                        path_copy = filename_str.to_string();
                        use urlencoding::decode;
                        let s = decode(&path_copy).unwrap();
                        path_copy = s.to_string();
                        // 获取到了真实的路径
                        let file_name = path_copy.clone();
                        let path_str = path_for_end
                            .strip_prefix("file://")
                            .unwrap_or(&path_for_end);
                        let decoded_path = decode(path_str).unwrap();
                        let mut source_file: std::fs::File =
                            File::open(std::path::Path::new(decoded_path.as_ref())).unwrap();
                        // 获取文件名
                        let file_name = extract_file_name(&path_copy, true);
                        match yiwen_read::file::save_file_private(&source_file, app, &file_name) {
                            Ok(_) => {}
                            Err(e) => {
                                return StringError {
                                    string: "".to_string(),
                                    err: e,
                                }
                            }
                        }
                    } else {
                        return StringError {
                            string: "".to_string(),
                            err: "获取文件名出错".to_string(),
                        };
                    }
                } else {
                    return StringError {
                        string: "".to_string(),
                        err: "获取文件名出错。".to_string(),
                    };
                }
                return StringError {
                    string: path_copy,
                    err: "".to_string(),
                };
            }
            None => {
                return StringError {
                    string: "".to_string(),
                    err: "取消了选择".to_string(),
                }
            }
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
        > = api.file_picker().pick_file(None, &["*/*"]);
        let file_op = match selected_file {
            Ok(file) => file,
            Err(_) => return StringError::err("用户取消了选择".to_string()),
        };
        let file_uri: tauri_plugin_android_fs::FileUri = match file_op {
            Some(file_uri) => {
                let file_name = api.get_name(&file_uri);
                let file_name: String = match file_name {
                    Ok(file_name) => file_name,
                    Err(_) => return StringError::err("文件名获取错误".to_string()),
                };
                let is_txt = yiwen_read::file::is_txt_extension(&file_name);
                if !is_txt {
                    return StringError::err("当前文件不是txt".to_string());
                }
                let mut source_file: tauri_plugin_android_fs::Result<std::fs::File> =
                    api.open_file_readable(&file_uri);
                let mut source_file = match source_file {
                    Ok(source_file) => source_file,
                    Err(e) => return StringError::err("文件名获取错误".to_string()),
                };
                match yiwen_read::file::save_file_private(&source_file, app, &file_name) {
                    Ok(_) => {}
                    Err(e) => return StringError::err(e),
                }
                return StringError::str(file_name);
            }
            None => return StringError::err("用户取消了选择".to_string()),
        };
    }
}
fn clone_file_to_app_path(file_path: String, app: tauri::AppHandle) -> Result<String, String> {
    let front_file = match fs::File::open(&file_path) {
        Ok(file) => file,
        Err(_) => return Err("读取文件出错".to_string()),
    };
    // 获取文件名
    let file_name = extract_file_name(&file_path, true);
    match yiwen_read::file::save_file_private(&front_file, app, &file_name) {
        Ok(_) => {}
        Err(e) => return Err(e),
    }
    Ok(file_name)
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
fn delete_save_file(app: tauri::AppHandle, name: String) -> bool {
    let file_path = get_app_path(&app, &name);
    use std::fs;
    if !file_path.is_empty() {
        match fs::remove_file(&file_path) {
            Ok(()) => {}
            Err(_) => {}
        }
    }
    true
}
#[tauri::command]
fn count_lines_txt(app: tauri::AppHandle, file_path: String) -> u64 {
    let mut file_path = file_path.to_string();
    file_path = get_app_path(&app, &file_path);
    let count = count_lines(file_path);
    match count {
        Ok(count) => count,
        Err(_) => 0,
    }
}

#[tauri::command]
 fn open_my_url(app: tauri::AppHandle, url: String)  {
    app.opener().open_url(url, None::<&str>);
}

#[tauri::command]
fn get_book_chapter(
    app: tauri::AppHandle,
    path: String,
    front: String,
    end: String,
) -> BookChapterData<Vec<book_models::BookChapter>> {
    let mut file_path = path.to_string();
    file_path = get_app_path(&app, &file_path);
    let ret = read_with_mmap_chapter(&app, file_path, front, end);
    let mut data: BookChapterData<Vec<book_models::BookChapter>> = BookChapterData {
        err: "".to_string(),
        data: vec![],
    };
    match ret {
        Ok(ret) => data.data = ret,
        Err(err) => data.err = err,
    };
    data
}
fn get_app_path(app: &AppHandle, file_name: &String) -> String {
    let private_path = app.path().app_data_dir().map_err(|e| e.to_string());
    let private_path = match private_path {
        Ok(private_path) => private_path,
        Err(_) => return "".to_string(),
    };
    let app_path = private_path.to_str().ok_or("Invalid UTF-8");
    let app_path = match app_path {
        Ok(app_path) => app_path.to_string(),
        Err(_) => "".to_string(),
    };
    let target_path = std::path::PathBuf::from(&app_path).join(file_name);
    target_path.to_string_lossy().into_owned()
}
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_fs::init());
    // 仅在非安卓平台添加 single_instance 插件
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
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
            platform,
            version,
            delete_save_file,
            get_book_chapter,
            open_my_url,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
