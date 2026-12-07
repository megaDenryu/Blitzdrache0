//! Listの構築時に検査する、空と名前の重複のエラー。

/// 再生の選択肢Listの不変条件を満たさない理由。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 再生の選択肢Listの生成Error {
    /// 選択肢が1つも無い。
    #[error("再生の選択肢Listには1つ以上の項目が必要である")]
    空の項目list,
    /// Listの中で同じ名前が使われている。
    #[error("再生の選択肢の名前が重なっている: {名前}")]
    名前の重複 {
        /// Listの中で2回以上使われた名前。
        名前: String,
    },
}

impl blitz_design::M不変Data for 再生の選択肢Listの生成Error {}
