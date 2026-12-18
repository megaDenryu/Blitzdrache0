//! @explain 平行投影の視野を作れない理由。

use blitz_math::メートル;

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 平行投影の視野の生成Error {
    /// @contract 映す範囲の縦の長さは有限の正の長さである。0以下か非数の縦の長さでは画面に何も映らない。
    #[error("映す範囲の縦の長さ{}メートルが有限の正の長さでない", .縦の長さ.値())]
    縦の長さが有限の正の長さでない { 縦の長さ: メートル },
}
