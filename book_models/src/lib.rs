use core::fmt;

use serde::{Deserialize, Serialize};
pub struct BookReadWorld {
    pub div_height: u64,
    pub div_width: u64,
    pub font_height: u64,
    pub font_width: u64,
}

impl BookReadWorld {
    pub fn get_book_rectangle(&self) -> BookRectangle {
        let height = self.div_height / self.font_height;
        let width = self.div_width / self.font_width;
        BookRectangle { height, width }
    }

    pub fn get_book_arr(&self) -> Vec<Font> {
        let BookRectangle { height, width } = self.get_book_rectangle();
        let mut book_vec: Vec<Font> = vec![];
        for row_index in 0..height {
            for font_index in 0..width {
                let font = Font {
                    is_full: false,
                    font: String::from("1"),
                    row_index,
                    font_index,
                    key: format!("{}-{}", row_index, font_index),
                };
                book_vec.push(font)
            }
        }
        book_vec
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Font {
    // 是不是全角
    pub is_full: bool,
    pub font: String,
    pub row_index: u64,
    pub font_index: u64,
    pub key: String,
}
impl Font {
    pub fn new(is_full: bool, font: String, row_index: u64, font_index: u64, key: String) -> Self {
        Self {
            is_full,
            font,
            row_index,
            font_index,
            key,
        }
    }
}

// 转换函数
pub fn convert_to_fonts(yiwen_data: Vec<Vec<YiwenReadOutput>>) -> Vec<Font> {
    let mut fonts = Vec::new();

    for (row_idx, row) in yiwen_data.iter().enumerate() {
        for (font_idx, yiwen_item) in row.iter().enumerate() {
            let font = Font::new(
                yiwen_item.is_full,
                yiwen_item.value.to_string(),
                yiwen_item.line_index as u64,
                yiwen_item.row_index as u64,
                format!("{}-{}", row_idx, font_idx), // 生成唯一key
            );
            fonts.push(font);
        }
    }

    fonts
}

pub struct BookRectangle {
    pub height: u64,
    pub width: u64,
}

/// 方向

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
    /// 方向没有改变
    None,
    Err,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResCom<T> {
    /// 响应码
    pub code: usize,
    /// 信息
    pub message: String,
    /// 是否成功，如果不成功，则应取信息中的内容。
    pub success: bool,
    /// 如果成功，取
    pub res: T,
}
impl<T> ResCom<T> {
    /// 创建成功响应
    pub fn success(data: T) -> Self {
        Self {
            code: 200,
            message: "".to_string(),
            success: true,
            res: data,
        }
    }
    /// 创建失败响应
    pub fn error(res: T, message: String) -> ResCom<T> {
        ResCom {
            code: 400,
            message,
            success: false,
            res,
        }
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct YiwenReadOutput {
    pub line_index: usize,
    pub row_index: usize,
    pub is_full: bool,
    pub value: char,
}
impl YiwenReadOutput {
    pub fn new(line_index: usize, row_index: usize, is_full: bool, value: char) -> Self {
        YiwenReadOutput {
            line_index,
            row_index,
            is_full,
            value,
        }
    }
}
impl fmt::Display for YiwenReadOutput {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[line {}, font:{},  value:{}, full: {}]",
            self.line_index, self.row_index, self.value, self.is_full
        )
    }
}
