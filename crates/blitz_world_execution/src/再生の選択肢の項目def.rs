//! 項目の名前と説明を所有し、ゲームのDLLの中の文字列を借りない。

use crate::再生の選択肢の名前def::再生の選択肢の名前;

/// 選択肢1つを表す、空でない名前と表示用の説明。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 再生の選択肢の項目 {
    名前: 再生の選択肢の名前,
    説明: String,
}

impl blitz_design::M不変Data for 再生の選択肢の項目 {}

impl 再生の選択肢の項目 {
    /// 名前と説明の所有する値から項目を作る。
    pub fn from名前と説明(名前: 再生の選択肢の名前, 説明: String) -> Self {
        Self { 名前, 説明 }
    }

    /// エディターが選び、ゲームの入口へ返す名前を貸す。
    pub fn 名前(&self) -> &再生の選択肢の名前 {
        &self.名前
    }

    /// 項目の表示に使う説明を貸す。
    pub fn 説明(&self) -> &str {
        &self.説明
    }
}
