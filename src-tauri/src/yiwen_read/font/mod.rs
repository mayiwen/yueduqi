//// 文字处理 src-tauri\src\yiwen_read\font
/// 判断一个字符串是全角还是半角
pub fn is_full_width(c: char) -> bool {
    match c as u32 {
        0x3000 => true,          // 全角空格
        0xFF01..=0xFF5E => true, // 全角字母、数字、标点符号
        _ => c > '\u{007F}',     // 其他全角字符（如中文、日文、韩文）
    }
}
