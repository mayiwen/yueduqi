//// 后端参数定义 src-tauri\src\yiwen_common\my_enum\mod.rs
use serde::Serialize;
/// 方向
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
    /// 方向没有改变
    None,
    Err,
}
#[derive(Clone, Debug, Serialize)]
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
