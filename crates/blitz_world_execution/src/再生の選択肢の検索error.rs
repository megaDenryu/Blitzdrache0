//! 過去に保存した名前など、現在のゲームに無い選択肢を拒むエラー。

/// 選んだ名前をゲームの再生の選択肢へ写せない理由。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 再生の選択肢の検索Error {
    /// 選んだ名前が、現在のゲームの一覧に無い。
    #[error("選んだ再生の選択肢は一覧に無い: {名前}")]
    一覧に無い名前 {
        /// エディターから受け取った、選んだ選択肢の名前。
        名前: String,
    },
}

impl blitz_design::M不変Data for 再生の選択肢の検索Error {}
