//// 入参出理 src-tauri\src\yiwen_read\input\mod.rs
use crate::yiwen_common::my_enum::Direction;
use std::fmt;
/** 临时的一个输入类 */
pub struct InputValue {
    /// 一本书的行号下标
    pub line_index: usize,
    /// 行中字号的下标
    pub row_index: usize,
    /// 方向 如果是
    pub direction: Direction,
    pub line_size: usize,
    pub row_size: usize,
    pub path: String,
}
impl InputValue {}
// 或者手动实现（适用于需要自定义调试格式的情况）
impl fmt::Debug for InputValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "InputValue {{ line_index: {}, row_index: {}, direction: {}, line_size: {}, row_size: {}, path: {} }}",
        self.line_index,
        self.row_index,
        match self.direction {
            Direction::Down => { "Down"},
            Direction::Up => { "Up"},
            _ => { "None"},
        },
        self.line_size,
        self.row_size,
        self.path
      )
    }
}
