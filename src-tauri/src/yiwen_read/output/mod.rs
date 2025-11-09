//// 出参定义 src-tauri\src\yiwen_read\output\mod.rs
use serde::Serialize;
use std::fmt;
#[derive(Clone, Copy, Debug, Serialize)]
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
