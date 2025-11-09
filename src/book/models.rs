//// 参数定义 src\book\models.rs
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)] // 必须实现 Clone
pub struct Book {
    // 路径
    pub path: String,
    // 书名
    pub name: String,
    // 总行数
    pub total_line: u64,
    // 行标
    pub line_index: u64,
    // 字标
    pub font_index: u64,
}
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)] // 必须实现 Clone
pub struct BookParams {
    #[serde(rename = "lineIndex")]
    pub line_index: u64,
    #[serde(rename = "rowIndex")]
    pub row_index: u64,
    #[serde(rename = "lineSize")]
    pub line_size: u64,
    #[serde(rename = "rowSize")]
    pub row_size: u64,
    pub direction: String,
    pub path: String,
    pub name: String,
}
pub struct ChangeLocalBook {
    pub row_index: u64,
    pub font_index: u64,
}
