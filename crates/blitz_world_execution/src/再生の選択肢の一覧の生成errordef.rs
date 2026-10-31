//! 一覧の構築時だけに検査する、空と名前の重複の誤り。

/// 再生の選択肢の一覧の不変条件を満たさない理由。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 再生の選択肢の一覧の生成Error {
    /// 選択肢が1つも無い。
    #[error("再生の選択肢の一覧には1つ以上の選択肢が必要である")]
    空の一覧,
    /// 一覧の中で同じ名前が使われている。
    #[error("再生の選択肢の名前が重なっている: {名前}")]
    名前の重複 { 名前: String },
}

impl blitz_design::M不変Data for 再生の選択肢の一覧の生成Error {}
