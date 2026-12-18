//! @explain 床の格子の入力: 層6のシーンビューがカメラから作って渡す、格子を置く視点。

#[path = "入力/格子を置く視点def.rs"]
mod 格子を置く視点def;

pub(super) use 格子を置く視点def::格子の面の決め方;
pub use 格子を置く視点def::格子を置く視点;
