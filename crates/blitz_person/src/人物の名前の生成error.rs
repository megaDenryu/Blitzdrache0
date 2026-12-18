//! @explain 人物の名前を作れなかったときの失敗。

/// @explain 人物の名前の生成Errorとは、人物の名前を空の文字列から作ろうとした失敗のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("人物の名前は空にできない")]
pub struct 人物の名前の生成Error;
