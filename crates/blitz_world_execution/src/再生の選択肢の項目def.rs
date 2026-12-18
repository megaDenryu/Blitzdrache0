//! @explain @contract 項目の名前と説明を所有し、ゲームのDLLの中の文字列を借りない。

use crate::再生の選択肢の名前def::再生の選択肢の名前;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 再生の選択肢の項目 {
    名前: 再生の選択肢の名前,
    説明: String,
}

impl blitz_design::M不変Data for 再生の選択肢の項目 {}

impl 再生の選択肢の項目 {
    pub fn from名前と説明(名前: 再生の選択肢の名前, 説明: String) -> Self {
        Self { 名前, 説明 }
    }

    pub fn 名前(&self) -> &再生の選択肢の名前 {
        &self.名前
    }

    pub fn 説明(&self) -> &str {
        &self.説明
    }
}
