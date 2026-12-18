//! @explain TypeScript の識別子に使えない、道具の種類の名前の構築の失敗。

/// @explain 道具の種類の名前の生成Errorとは、名前が空か、識別子に使えない文字を持つために名前を作れない理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("道具の種類の名前 {名前:?} は TypeScript の識別子に使えない")]
pub struct 道具の種類の名前の生成Error {
    名前: String,
}

impl 道具の種類の名前の生成Error {
    pub(crate) fn from名前(名前: &str) -> Self {
        Self { 名前: 名前.to_owned() }
    }
}
