//// 通用方法定义 src\util\mod.rs
use wasm_bindgen::JsValue;
use web_sys::window;
pub mod storage;
/// 使用字符串处理提取文件名（兼容多平台）
/// include_extension: true 包含后缀，false 不包含后缀
pub fn extract_file_name(path_str: &str, include_extension: bool) -> String {
    // 处理 Windows 和 Unix 路径分隔符
    let normalized = path_str.replace('\\', "/");
    // 获取完整的文件名（包含后缀）
    let full_filename = if let Some(last_slash) = normalized.rfind('/') {
        if last_slash + 1 < normalized.len() {
            &normalized[last_slash + 1..]
        } else {
            ""
        }
    } else {
        &normalized
    };
    if include_extension {
        // 返回包含后缀的文件名
        full_filename.to_string()
    } else {
        // 去掉后缀
        if let Some(dot_index) = full_filename.rfind('.') {
            if dot_index > 0 {
                // 确保点号不在开头
                full_filename[..dot_index].to_string()
            } else {
                full_filename.to_string()
            }
        } else {
            // 没有后缀
            full_filename.to_string()
        }
    }
}
