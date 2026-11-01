//! 欄の選択肢: インスペクターの欄が持つ、今選んでいる名前と、選べる名前の並びの組。層4が所有する値であり、世界実行の見せる選択肢を層4へ持ち込まない。
//! 今の名前が選べる名前の並びに在ることは、この型が確かめない。ゲームが答えた値は世界実行の見せる選択肢が確かめた後であり、この型はそれをそのまま運ぶためである。

use blitz_design::{MValueObject, M不変Data};

/// 欄の選択肢とは、インスペクターの欄が持つ、今選んでいる名前と、選べる名前の並びの組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 欄の選択肢 {
    今の名前: String,
    選べる名前list: Vec<String>,
}

impl M不変Data for 欄の選択肢 {}
impl MValueObject for 欄の選択肢 {}

impl 欄の選択肢 {
    /// 今の名前と選べる名前の並びから作る。
    pub fn from今の名前と選べる名前list(今の名前: String, 選べる名前list: Vec<String>) -> Self {
        Self { 今の名前, 選べる名前list }
    }

    /// 選べる名前の並びを変えずに、今の名前だけを替えた欄の選択肢。利用者が選んだ名前から、書き込む値を作るときに使う。
    #[must_use]
    pub fn with今の名前(&self, 今の名前: String) -> Self {
        Self {
            今の名前,
            選べる名前list: self.選べる名前list.clone(),
        }
    }

    /// 今選んでいる名前。
    pub fn 今の名前(&self) -> &str {
        &self.今の名前
    }

    /// 選べる名前を、ゲームが答えた順に並べた並び。
    pub fn 選べる名前list(&self) -> &[String] {
        &self.選べる名前list
    }
}
