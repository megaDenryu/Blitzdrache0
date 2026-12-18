//! @explain 全方向へ広げる長さを作るときに破れる条件。

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum 全方向へ広げる長さの生成Error {
    #[error("全方向へ広げる長さが有限でない: {長さのメートル}")]
    長さが非有限 {
        長さのメートル: f64,
    },
    /// @explain @contract 広げる長さが負だった。負の長さで広げた箱は裏返る。
    #[error("全方向へ広げる長さが負である: {長さのメートル}")]
    長さが負 {
        長さのメートル: f64,
    },
}
