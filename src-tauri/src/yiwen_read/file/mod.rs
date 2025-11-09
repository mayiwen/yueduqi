// 文件处理 src-tauri\src\yiwen_read\file\mod.rs
use crate::yiwen_read;
use encoding_rs::GB18030;
use std::fs::File;
use std::io::{BufReader, Read};
use std::io::{Seek, SeekFrom, Write};
use tauri::{AppHandle, Manager};
/// 判断是否是中文编码 gb2312 gbk
pub fn is_18030(file: &File) -> bool {
    let mut reader = BufReader::new(file);
    let mut buffer = Vec::new();
    // 读取文件内容
    if reader.read_to_end(&mut buffer).is_err() {
        return false;
    }
    if buffer.is_empty() {
        return false;
    }
    // 检查BOM
    if buffer.len() >= 4 && &buffer[0..3] == [0xEF, 0xBB, 0xBF] {
        println!("bom");
        return false;
    }
    // 新增：先检查UTF-8编码，如果是有效的UTF-8直接返回false
    if String::from_utf8(buffer.clone()).is_ok() {
        println!("bom,");
        return false;
    }

    // 第一步：检查GB18030 BOM
    if buffer.len() >= 4 && &buffer[0..4] == [0x84, 0x31, 0x95, 0x33] {
        return true;
    }
    // 第二步：使用encoding_rs检测GB18030编码
    let (decoded, actual_encoding, had_errors) = GB18030.decode(&buffer);
    // 如果成功解码且没有错误，并且实际使用的编码是GB18030
    if !had_errors && actual_encoding == GB18030 {
        // 进一步验证：重新编码检查一致性
        let reencoded = GB18030.encode(&decoded);
        let original_str = String::from_utf8_lossy(&buffer);
        let reencoded_str = String::from_utf8_lossy(&reencoded.0);
        // 如果重新编码后的结果与原始数据基本一致，则认为是GB18030
        if contents_similar(&original_str, &reencoded_str) {
            return true;
        }
    }
    false
}
// 辅助函数：比较两个字符串内容的相似度
fn contents_similar(s1: &str, s2: &str) -> bool {
    let len1 = s1.chars().count();
    let len2 = s2.chars().count();
    if len1 == 0 || len2 == 0 {
        return false;
    }
    // 简单的相似度检查：字符数相差不超过30%
    (len1 as f32 - len2 as f32).abs() / (len1 as f32).max(len2 as f32) < 0.3
}
// 简化版本（如果不需要重新编码验证）
fn detect_encoding_with_bom_text_simple(file_path: &str) -> bool {
    let file = match File::open(file_path) {
        Ok(file) => file,
        Err(_) => return false,
    };
    let mut reader = BufReader::new(file);
    let mut buffer = Vec::new();
    if reader.read_to_end(&mut buffer).is_err() {
        return false;
    }
    if buffer.is_empty() {
        return false;
    }
    // 检查BOM
    if buffer.len() >= 4 && &buffer[0..4] == [0x84, 0x31, 0x95, 0x33] {
        return true;
    }
    // 使用encoding_rs直接检测
    let (_, actual_encoding, had_errors) = GB18030.decode(&buffer);
    !had_errors && actual_encoding == GB18030
}
pub fn convert_gb18030_to_utf8(
    input_path: &str,
    output_path: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // 读取原始文件内容
    let mut file = File::open(input_path)?;
    let mut buffer = Vec::new();
    file.read_to_end(&mut buffer)?;
    if buffer.is_empty() {
        return Err("文件为空".into());
    }
    // 移除GB18030 BOM（如果存在）
    let content = if buffer.len() >= 4 && &buffer[0..4] == [0x84, 0x31, 0x95, 0x33] {
        &buffer[4..] // 跳过BOM
    } else {
        &buffer[..] // 没有BOM，使用全部内容
    };
    // 将GB18030解码为UTF-8
    let (decoded, _, had_errors) = GB18030.decode(content);
    let utf8_content = decoded.into_owned();
    if had_errors {}
    // 写入UTF-8文件
    let mut output_file = File::create(output_path)?;
    output_file.write_all(utf8_content.as_bytes())?;
    output_file.flush()?;
    Ok(())
}
pub fn is_file_empty(file: &File) -> bool {
    let metadata = file.metadata();
    match metadata {
        Ok(metadata) => metadata.len() == 0,
        Err(_) => true,
    }
}
/// 保存文件到应用私有目录
pub fn save_file_private(
    mut front_file: &File,
    app: AppHandle,
    file_name: &String,
) -> Result<(), String> {
    let is_blank = is_file_empty(&front_file);
    if is_blank {
        return Err("空文件无法添加".to_string());
    };
    // 复制文件到项目路径
    let private_path = app.path().app_data_dir().map_err(|e| e.to_string())?;
    let app_path = private_path.to_str().ok_or("Invalid UTF-8")?.to_string();
    std::fs::create_dir_all(&app_path)
        .map_err(|e| format!("Failed to create app directory '{}': {}", app_path, e))?;
    // 判断当前文件的编码方式
    let is_18030 = yiwen_read::file::is_18030(&front_file);
    println!("是m18030吗？{}i", is_18030);
    let target_path = std::path::PathBuf::from(&app_path).join(file_name);
    // 如果不是18030 要 转成18030
    if is_18030 {
        // 重置文件指针到开头（因为 is_18030 可能已经读取了部分内容）
        front_file
            .seek(SeekFrom::Start(0))
            .map_err(|_| "重置文件指针出错".to_string())?;
        // 读取原始内容
        let mut content = Vec::new();
        front_file
            .read_to_end(&mut content)
            .map_err(|_| "读取文件内容出错".to_string())?;
        // 转换编码
        let (decoded, _, had_errors) = GB18030.decode(&content);
        if had_errors {
            return Err("GB18030 解码出错".to_string());
        }
        let utf8_content = decoded.into_owned();
        // 将转换后的 UTF-8 内容写入目标文件
        let mut dest_file = match std::fs::File::create(&target_path) {
            Ok(dest_file) => dest_file,
            Err(_) => {
                return Err("写入文件失败is_18030".to_string());
            }
        };
        dest_file.write_all(utf8_content.as_bytes()).map_err(|e| {
            format!(
                "Failed to write to destination file '{:?}': {}",
                target_path, e
            )
        })?;
    } else {
        front_file
            .seek(SeekFrom::Start(0))
            .map_err(|_| "重置文件指针出错".to_string())?;
        let mut buffer: Vec<u8> = Vec::new();
        front_file
            .read_to_end(&mut buffer)
            .map_err(|e| format!("Failed to read from source file: {}", e))?;
        // 4. 创建目标文件并写入内容
        let mut dest_file = match std::fs::File::create(&target_path) {
            Ok(dest_file) => dest_file,
            Err(_) => {
                return Err("写入文件失败2".to_string());
            }
        };
        dest_file.write_all(&buffer).map_err(|e| {
            format!(
                "Failed to write to destination file 2 '{:?}': {}",
                target_path, e
            )
        })?;
    }
    Ok(())
}
/// 根据文件名判断是不是txt
pub fn is_txt_extension(file_name: &str) -> bool {
    file_name
        .rsplit('.')
        .next()
        .filter(|ext| !ext.is_empty())
        .map_or(false, |ext| ext.eq_ignore_ascii_case("txt"))
}
