//// localstrorange 存储 src\util\storage.rs
use crate::book::models::Book;
use web_sys::window;
const STORAGE_KEY: &str = "books_data";
/// 将书籍向量保存到 localStorage
pub fn save_books(books: &[Book]) -> Result<(), String> {
    // 序列化为 JSON 字符串
    let json_string = serde_json::to_string(books).map_err(|e| format!("序列化失败: {}", e))?;
    // 获取 window 和 localStorage
    let window = window().ok_or("无法获取 window 对象")?;
    let storage = window
        .local_storage()
        .map_err(|_| "无法访问 localStorage")?
        .ok_or("localStorage 不可用")?;
    // 存储到 localStorage
    storage
        .set_item(STORAGE_KEY, &json_string)
        .map_err(|_| "存储数据失败")?;
    Ok(())
}
/// 从 localStorage 读取书籍向量
pub fn load_books() -> Result<Vec<Book>, String> {
    // 获取 window 和 localStorage
    let window = window().ok_or("无法获取 window 对象")?;
    let storage = window
        .local_storage()
        .map_err(|_| "无法访问 localStorage")?
        .ok_or("localStorage 不可用")?;
    // 从 localStorage 获取数据
    if let Some(json_string) = storage.get_item(STORAGE_KEY).map_err(|_| "读取数据失败")? {
        // 反序列化为书籍向量
        let books =
            serde_json::from_str(&json_string).map_err(|e| format!("反序列化失败: {}", e))?;
        Ok(books)
    } else {
        // 如果没有数据，返回空向量
        Ok(Vec::new())
    }
}
/// 将 u64 数据保存到 localStorage 的指定键中
pub fn save_to_local_storage_u64(key: &str, data: u64) -> Result<(), String> {
    // 将 u64 转换为字符串
    let data_str = data.to_string();
    // 获取 window 和 localStorage
    let window = window().ok_or("无法获取 window 对象")?;
    let storage = window
        .local_storage()
        .map_err(|_| "无法访问 localStorage")?
        .ok_or("localStorage 不可用")?;
    // 存储到 localStorage
    storage
        .set_item(key, &data_str)
        .map_err(|_| format!("存储数据到键 '{}' 失败", key))?;
    Ok(())
}
/// 从 localStorage 的指定键中读取 u64 数据
pub fn load_from_local_storage_u64(key: &str) -> Result<Option<u64>, String> {
    // 获取 window 和 localStorage
    let window = window().ok_or("无法获取 window 对象")?;
    let storage = window
        .local_storage()
        .map_err(|_| "无法访问 localStorage")?
        .ok_or("localStorage 不可用")?;
    // 从 localStorage 获取数据
    match storage
        .get_item(key)
        .map_err(|_| format!("从键 '{}' 读取数据失败", key))?
    {
        Some(value_str) => {
            // 将字符串解析为 u64
            match value_str.parse::<u64>() {
                Ok(value) => Ok(Some(value)),
                Err(_) => Err(format!("解析键 '{}' 的数据失败: 不是有效的 u64 值", key)),
            }
        }
        None => Ok(None), // 键不存在，返回 None
    }
}
/// 将字符串数据保存到 localStorage 的指定键中
pub fn save_to_local_storage_string(key: &str, data: String) -> Result<(), String> {
    // 直接使用传入的字符串，不需要转换
    // 获取 window 和 localStorage
    let window = window().ok_or("无法获取 window 对象")?;
    let storage = window
        .local_storage()
        .map_err(|_| "无法访问 localStorage")?
        .ok_or("localStorage 不可用")?;
    // 存储到 localStorage
    storage
        .set_item(key, &data)
        .map_err(|_| format!("存储数据到键 '{}' 失败", key))?;
    Ok(())
}
/// 从 localStorage 的指定键中读取字符串数据
pub fn load_from_local_storage_string(key: &str) -> Result<Option<String>, String> {
    // 获取 window 和 localStorage
    let window = window().ok_or("无法获取 window 对象")?;
    let storage = window
        .local_storage()
        .map_err(|_| "无法访问 localStorage")?
        .ok_or("localStorage 不可用")?;
    // 从 localStorage 获取数据
    storage
        .get_item(key)
        .map_err(|_| format!("从键 '{}' 读取数据失败", key))
}
