//! 見せる物の名前と見せる欄の名前を作るときに断る理由。

/// 見せる名前を作れない理由。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 見せる名前の生成Error {
    /// 名前が空の文字列である。
    #[error("見せる名前は空にできない")]
    空の名前,
}

impl blitz_design::M不変Data for 見せる名前の生成Error {}
impl blitz_design::MValueObject for 見せる名前の生成Error {}
