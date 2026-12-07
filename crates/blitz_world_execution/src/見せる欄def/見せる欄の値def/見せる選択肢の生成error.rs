//! 見せる選択肢を作るときに断る理由。

/// 見せる選択肢を作れない理由。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 見せる選択肢の生成Error {
    /// 今の名前が、選べる名前の並びに無い。
    #[error("今の名前が選べる名前の並びに無い: {今の名前}")]
    今の名前が選べる名前に無い {
        /// 選べる名前の並びに無かった、今の名前。
        今の名前: String,
    },
}

impl blitz_design::M不変Data for 見せる選択肢の生成Error {}
impl blitz_design::MValueObject for 見せる選択肢の生成Error {}
