//! @explain 過去に保存した名前など、現在のゲームに無い選択肢を拒むエラー。

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 再生の選択肢の検索Error {
    #[error("選んだ再生の選択肢は一覧に無い: {名前}")]
    一覧に無い名前 {
        名前: String,
    },
}

impl blitz_design::M不変Data for 再生の選択肢の検索Error {}
