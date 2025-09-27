use memmap2::Mmap;
use std::{fmt::format, fs};
use std::{fs::File, str::Chars, sync::Condvar};

use tauri::path::BaseDirectory;
use tauri::{plugin, AppHandle, Emitter, Manager};

use crate::{yiwen_common::my_enum::Direction, yiwen_read::font::is_full_width};

use super::{input::InputValue, output::YiwenReadOutput};
type OutPutResult = Vec<Vec<Option<YiwenReadOutput>>>;
type OutVec = Vec<Vec<YiwenReadOutput>>;

// 通过这个方法得到一个布局
pub fn get_layout(line_size: usize, row_size: usize) -> OutPutResult {
    let mut vec: OutPutResult = vec![vec![None; row_size]; line_size];
    vec
}

pub fn get_layout_font_core(
    input: &InputValue,
    app: AppHandle,
) -> Result<Vec<Vec<YiwenReadOutput>>, String> {
    match input.direction {
        // 向下翻页的逻辑
        Direction::Down => {
            println!("{}", "执行了向下点击的操作");
            let ret = get_one_page_when_downn(&input, app);

            match ret {
                Ok(ret) => {
                    return Ok(ret);
                }
                Err(err) => {
                    return Err(err.to_string());
                }
            }
        }
        // 向上翻页的逻辑
        Direction::Up => {
            println!("{}", "执行了向上点击的操作");
            let ret = get_one_page_when_up(&input, app);
            if input.line_index == 0 && input.row_index == 0 {
                return Err("当前已在第一行，无法向上翻页！".to_string());
            }
            match ret {
                Ok(ret) => {
                    return Ok(ret);
                }
                Err(err) => {
                    // println!("{}p", err)
                    return Err(err.to_string());
                }
            }
        }
        Direction::None => {
            println!(
                "{}",
                "触发此操作的场景有：1、第一次点击书本进入页面。2、用户缩放屏幕触发重置。"
            );
            let ret = get_one_page_when_reload(&input, app);

            match ret {
                Ok(ret) => {
                    return Ok(ret);
                }
                Err(err) => {
                    return Err(err.to_string());
                    // println!("{}p", err)
                }
            }
        }
        // 向下翻页的逻辑
        // Direction::Up => {},
        // 如果没有翻页，而是改变的屏幕大小
        // Direction::None => {},
        // 其他属于未定义的操作，不做任何事情。
        _ => {}
    };
    Err("this is default".to_string())
}
pub fn get_layout_font(input: &InputValue) -> OutPutResult {
    let mut vec: Vec<Vec<Option<YiwenReadOutput>>> = get_layout(input.line_size, input.row_size);
    match input.direction {
        // 向下翻页的逻辑
        Direction::Down => {}
        Direction::None => {}
        // 向下翻页的逻辑
        // Direction::Up => {},
        // 如果没有翻页，而是改变的屏幕大小
        // Direction::None => {},
        // 其他属于未定义的操作，不做任何事情。
        _ => {}
    }
    vec
}

fn get_one_page_when_reload(
    input: &InputValue,
    app: AppHandle,
) -> Result<Vec<Vec<YiwenReadOutput>>, &str> {
    let ret = read_with_mmap(input, app);
    let ret: Vec<Vec<YiwenReadOutput>> = match ret {
        Ok(str) => str,
        Err(error) => return Err(error),
    };
    Ok(ret)
}
fn get_one_page_when_downn(
    input: &InputValue,
    app: AppHandle,
) -> Result<Vec<Vec<YiwenReadOutput>>, &str> {
    let ret = read_with_mmap_down(input, app);
    let ret: Vec<Vec<YiwenReadOutput>> = match ret {
        Ok(str) => str,
        Err(error) => return Err(error),
    };
    Ok(ret)
}
fn get_one_page_when_up(
    input: &InputValue,
    app: AppHandle,
) -> Result<Vec<Vec<YiwenReadOutput>>, &str> {
    let ret = read_with_mmap_up(input, app);
    let ret: Vec<Vec<YiwenReadOutput>> = match ret {
        Ok(str) => str,
        Err(error) => return Err(error),
    };
    Ok(ret)
}

fn read_with_mmap(
    input: &InputValue,
    app: AppHandle,
) -> Result<Vec<Vec<YiwenReadOutput>>, &'static str> {
    let file;
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let private_path = app.path().app_data_dir();
        let private_path = match private_path {
            Ok(private_path) => private_path,
            Err(_) => return Err("私有路径出错"),
        };
        let app_path = private_path.to_str().ok_or("Invalid UTF-8")?.to_string();
        let target_path = std::path::PathBuf::from(&app_path).join(&input.path.clone());
        file = match File::open(target_path.to_string_lossy().into_owned().clone()) {
            Ok(file) => file,
            Err(_) => {
                return Err("open file is error, the file is not exist or cannot read this file");
            }
        };
    }

    #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
    {
        file = match File::open(input.path.clone()) {
            Ok(file) => file,
            Err(_) => {
                return Err("open file is error, the file is not exist or cannot read this file");
            }
        };
    }

    let mmap = unsafe { Mmap::map(&file) };
    let mmap = match mmap {
        Ok(mmap) => mmap,
        Err(_) => return Err("mmap Err"),
    };
    // 内存映射
    let content = match std::str::from_utf8(&mmap) {
        Ok(con) => con,
        Err(_) => return Err("读取文件出错。"),
    };
    // 计算行数（比直接 split('\n') 更高效）

    let mut count = 0;
    let mut a = 100;
    let b = 900;

    let lines: Vec<String> = content
        .lines()
        .map(|line| line.chars().collect())
        // .rev()
        .collect();
    // when the
    // let mut vec: Vec<Vec<Option<YiwenReadOutput>>> = get_layout(input.line_size, input.row_size);
    let line_count = content.lines().count();
    let mut end_line_end_row_index = 0;
    if let Some(last_line) = lines.last() {
        // 直接获取最后一行
        if !last_line.is_empty() {
            // 获取最后一行的最后一个字符的索引（UTF-8字符位置，不是字节位置）
            let last_char_index = last_line.len() - 1;
            end_line_end_row_index = last_char_index;
        }
    }

    let mut vec_collect = vec![];
    let mut open = false;
    let mut is_will_move = false;
    for (index, line) in lines.iter().enumerate() {
        if index == input.line_index {
            open = true
        }
        if !open {
            continue;
        }
        if open {
            let mut vec_ret = get_a_vec_by_string(line, input.row_size, index);
            // 获取到这个vec后，我就开始循环这个vec。把vec里面的值，拿出来，给网页显示用。
            for item in vec_ret {
                let start_row_index = item[0].row_index;
                let end_row_index = item[item.len() - 1].row_index;

                if is_will_move {
                    vec_collect.push(item);
                    // push 之后，我会判断，这个数组满了没？ 如果满了，就要打断这个循环了。
                    if vec_collect.len() == input.line_size {
                        open = false;
                        break;
                    }
                } else {
                    // 我会判断这个下标。
                    if input.row_index >= start_row_index && input.row_index <= end_row_index {
                        println!(
                            "{} - {} - {} - {}",
                            input.row_index, start_row_index, input.row_index, end_row_index
                        );
                        is_will_move = true;
                        vec_collect.push(item);
                        // push 之后，我会判断，这个数组满了没？ 如果满了，就要打断这个循环了。
                        if vec_collect.len() == input.line_size {
                            open = false;
                            break;
                        }
                    }
                }
            }
        }
    }
    if vec_collect.len() < input.line_size {
        // 如果不足一屏，要增补内容至一屏
        for _ in 0..input.line_size - vec_collect.len() {
            vec_collect.push(vec![
                YiwenReadOutput::new(
                    line_count - 1,
                    end_line_end_row_index,
                    false,
                    ' '
                );
                input.row_size
            ]);
        }
    }
    Ok(vec_collect)
}
fn read_with_mmap_down(
    input: &InputValue,
    app: AppHandle,
) -> Result<Vec<Vec<YiwenReadOutput>>, &'static str> {
    let file;
     #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let private_path = app.path().app_data_dir();
        let private_path = match private_path {
            Ok(private_path) => private_path,
            Err(_) => return Err("私有路径出错"),
        };
        let app_path = private_path.to_str().ok_or("Invalid UTF-8")?.to_string();
        let target_path = std::path::PathBuf::from(&app_path).join(&input.path.clone());
        file = match File::open(target_path.to_string_lossy().into_owned().clone()) {
            Ok(file) => file,
            Err(_) => {
                return Err("open file is error, the file is not exist or cannot read this file");
            }
        };
    }

    #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
    {
        file = match File::open(input.path.clone()) {
            Ok(file) => file,
            Err(_) => {
                return Err("open file is error, the file is not exist or cannot read this file");
            }
        };
    }
    let mmap = unsafe { Mmap::map(&file) };
    let mmap = match mmap {
        Ok(mmap) => mmap,
        Err(_) => return Err("mmap Err"),
    };
    // 内存映射
    // 内存映射
    let content = match std::str::from_utf8(&mmap) {
        Ok(con) => con,
        Err(_) => return Err("读取文件出错。"),
    };
    // 计算行数（比直接 split('\n') 更高效）
    let lines: Vec<String> = content.lines().map(|line| line.chars().collect()).collect();

    let line_count = content.lines().count();
    let mut end_line_end_row_index = 0;
    if let Some(last_line) = lines.last() {
        // 直接获取最后一行
        if !last_line.is_empty() {
            // 获取最后一行的最后一个字符的索引（UTF-8字符位置，不是字节位置）
            let last_char_index = last_line.len() - 1;
            end_line_end_row_index = last_char_index;
        }
    }
    if input.line_index == line_count - 1 && input.row_index == end_line_end_row_index {
        return Err("当前已在最后一行，无法翻页");
    }
    let mut vec_collect = vec![];
    let mut open = false;
    let mut is_will_move = false;
    for (index, line) in lines.iter().enumerate() {
        if index == input.line_index {
            open = true
        }
        if !open {
            continue;
        }
        if open {
            let mut vec_ret = get_a_vec_by_string(line, input.row_size, index);
            // 获取到这个vec后，我就开始循环这个vec。把vec里面的值，拿出来，给网页显示用。
            for item in vec_ret {
                let start_row_index = item[0].row_index;
                let end_row_index = item[item.len() - 1].row_index;
                if is_will_move {
                    vec_collect.push(item);
                    // push 之后，我会判断，这个数组满了没？ 如果满了，就要打断这个循环了。
                    if vec_collect.len() == input.line_size {
                        open = false;
                        break;
                    }
                } else {
                    // 我会判断这个下标。
                    if input.row_index >= start_row_index && input.row_index <= end_row_index {
                        is_will_move = true;
                        continue;
                    }
                }
            }
        }
    }
    if vec_collect.len() < input.line_size {
        // 如果不足一屏，要增补内容至一屏
        for _ in 0..input.line_size - vec_collect.len() {
            vec_collect.push(vec![
                YiwenReadOutput::new(
                    line_count - 1,
                    end_line_end_row_index,
                    false,
                    ' '
                );
                input.row_size
            ]);
        }
    }
    // println!("{:?}", vec_collect);
    Ok(vec_collect)
}
fn read_with_mmap_up(
    input: &InputValue,
    app: AppHandle,
) -> Result<Vec<Vec<YiwenReadOutput>>, &'static str> {
    let file;
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let private_path = app.path().app_data_dir();
        let private_path = match private_path {
            Ok(private_path) => private_path,
            Err(_) => return Err("私有路径出错"),
        };
        let app_path = private_path.to_str().ok_or("Invalid UTF-8")?.to_string();
        let target_path = std::path::PathBuf::from(&app_path).join(&input.path.clone());
        file = match File::open(target_path.to_string_lossy().into_owned().clone()) {
            Ok(file) => file,
            Err(_) => {
                return Err("open file is error, the file is not exist or cannot read this file");
            }
        };
    }

    #[cfg(any(target_os = "windows", target_os = "macos", target_os = "linux"))]
    {
        file = match File::open(input.path.clone()) {
            Ok(file) => file,
            Err(_) => {
                return Err("open file is error, the file is not exist or cannot read this file");
            }
        };
    }
    let mmap = unsafe { Mmap::map(&file) };
    let mmap = match mmap {
        Ok(mmap) => mmap,
        Err(_) => return Err("mmap Err"),
    };
    // 内存映射
    // 内存映射
    let content = match std::str::from_utf8(&mmap) {
        Ok(con) => con,
        Err(_) => return Err("读取文件出错。"),
    };

    let lines: Vec<String> = content
        .lines()
        .map(|line| line.chars().collect())
        .rev()
        .collect();
    let line_count = content.lines().count();
    let mut vec_collect: Vec<Vec<YiwenReadOutput>> = vec![];
    let mut open = false;
    let mut is_will_move = false;
    for (index, line) in lines.iter().enumerate() {
        if input.line_index == { line_count - 1 - index } {
            open = true
        }
        if !open {
            continue;
        }
        if open {
            let mut vec_ret = get_a_vec_by_string(line, input.row_size, line_count - 1 - index);
            // 获取到这个vec后，我就开始循环这个vec。把vec里面的值，拿出来，给网页显示用。
            for index_i in (0..vec_ret.len()).rev() {
                let start_row_index = vec_ret[index_i][0].row_index;
                let end_row_index = vec_ret[index_i][vec_ret[index_i].len() - 1].row_index;
                if is_will_move {
                    vec_collect.insert(0, vec_ret[index_i].clone());
                    // push 之后，我会判断，这个数组满了没？ 如果满了，就要打断这个循环了。
                    if vec_collect.len() == input.line_size {
                        open = false;
                        break;
                    }
                } else {
                    // 我会判断这个下标。
                    if input.row_index >= start_row_index && input.row_index <= end_row_index {
                        is_will_move = true;
                        continue;
                    }
                }
            }
        }
    }
    if vec_collect.len() < input.line_size {
        // 如果不足一屏，要增补内容至一屏
        for _ in 0..input.line_size - vec_collect.len() {
            vec_collect.insert(
                0,
                vec![YiwenReadOutput::new(0, 0, false, ' '); input.row_size],
            );
        }
    }
    Ok(vec_collect)
}

fn get_vec(input: &InputValue, st: &str) {}

fn get_a_vec_by_string(st: &String, row_size: usize, line_index: usize) -> OutVec {
    let mut out_line_vec: OutVec = vec![];
    if st.is_empty() {
        // 如果当前是个空行，需要返回一个空行。然击把当前行所需要的列填满
        out_line_vec.push(vec![
            YiwenReadOutput::new(line_index, 0, false, ' ');
            row_size
        ]);
        return out_line_vec;
    }
    // 带索引的字符遍历
    let mut end_index = 0;
    for (i, c) in st.char_indices() {
        if out_line_vec.len() == 0 || out_line_vec[out_line_vec.len() - 1].len() == row_size {
            let veci = vec![];
            out_line_vec.push(veci)
        }
        let is_full = is_full_width(c);
        let yiwen_read_output = YiwenReadOutput::new(line_index, i, is_full, c);
        // when font is full and font at line end。
        if c == '\t' {
            for _ in 0..4 {
                if out_line_vec[out_line_vec.len() - 1].len() == row_size {
                    continue;
                    // let veci = vec![];
                    // out_line_vec.push(veci);
                    // let mut current_line = out_line_vec.last_mut().unwrap();
                    // current_line.push(YiwenReadOutput::new(line_index, i, false, ' '));
                } else {
                    let mut current_line = out_line_vec.last_mut().unwrap();
                    current_line.push(YiwenReadOutput::new(line_index, i, false, ' '));
                }
            }
            end_index = i;
            continue;
        }
        let mut current_line = out_line_vec.last_mut().unwrap();
        if is_full && current_line.len() + 1 == row_size {
            current_line.push(YiwenReadOutput::new(line_index, i - 1, false, ' '));
            let veci = vec![];
            out_line_vec.push(veci);
            current_line = out_line_vec.last_mut().unwrap();
            current_line.push(yiwen_read_output);
            current_line.push(YiwenReadOutput::new(line_index, i, false, ' '));
        } else if is_full {
            current_line.push(yiwen_read_output);
            current_line.push(YiwenReadOutput::new(line_index, i, false, ' '));
        } else {
            current_line.push(yiwen_read_output);
        }
        end_index = i;
    }
    let current_line = out_line_vec.last_mut().unwrap();

    if current_line.len() != row_size {
        let a = row_size - current_line.len();
        for _ in 0..a {
            current_line.push(YiwenReadOutput::new(line_index, end_index, false, ' '));
        }
    }
    out_line_vec
}
pub fn string_to_chars(s: &String) -> Chars {
    s.chars()
}
#[test]
fn test_get_a_vec_by_string() {
    let str = String::from("Rust是一种高效的编程语言，它的slogan是\"Rust empowers everyone to build reliable and efficient software.\" 今天我们要学习如何用Rust处理中文Chinese和英文English混合的文本text。 特别注意事项：1. ASCII字符如'A'、'1'等占1个位置 2. 中文汉字如'中'、'文'等全角字符占2个位置 3. Emoji如🦀也占2个位置 4. 标点符号：中文\"，\"占2位，英文\",\"占1位 测试用例：\"Hello世界！\" → 应该显示为：H e l l o 世 界 ! 1 1 1 1 1 2 2 1");
    get_a_vec_by_string(&str, 10, 0);
}
