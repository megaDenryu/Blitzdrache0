//! @explain 人物の識別子を作れなかったときの失敗。

/// @explain 人物の識別子の生成Errorとは、人物の識別子を空の文字列から作ろうとした失敗のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("人物の識別子は空にできない")]
pub struct 人物の識別子の生成Error;
