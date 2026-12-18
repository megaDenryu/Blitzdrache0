//! @explain カメラの操作意図を作れない理由。

/// @explain カメラの操作意図の生成Errorとは、距離に掛ける倍率が非有限であり、カメラの距離を非数にするため、操作意図を作らずに拒んだ理由のことである。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum カメラの操作意図の生成Error {
    #[error("カメラの操作意図の距離倍率{距離倍率}が有限でない")]
    非有限の距離倍率 { 距離倍率: f32 },
}
