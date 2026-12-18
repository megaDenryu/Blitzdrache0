//! @explain @contract 再生中の世界の見せ方: 再生中のゲームが1回に答えた、見せる物の列。層4が所有する値であり、世界実行の見せる物の一覧を層4へ持ち込まない。
//! 列はゲームが答えた順である。インスペクターは、選んでいる物の名前を層4が持ち、次の見せ方にその名前が無ければ先頭の物を選ぶ。

use blitz_design::{M不変Data, M観測結果};

use crate::{再生中の物, 再生中の物の名前};

/// @explain 再生中の世界の見せ方とは、再生中のゲームが1回に答えた、見せる物の、ゲームが答えた順の並びのことである。空でもよい。
#[derive(Debug, Clone, PartialEq)]
pub struct 再生中の世界の見せ方 {
    物list: Vec<再生中の物>,
}

impl M不変Data for 再生中の世界の見せ方 {}
impl M観測結果 for 再生中の世界の見せ方 {}

impl 再生中の世界の見せ方 {
    pub fn from物list(物list: Vec<再生中の物>) -> Self {
        Self { 物list }
    }

    pub fn 物list(&self) -> &[再生中の物] {
        &self.物list
    }

    pub fn find物(&self, 物の名前: &再生中の物の名前) -> Option<&再生中の物> {
        self.物list.iter().find(|物| 物.名前() == 物の名前)
    }

    pub fn 先頭の物(&self) -> Option<&再生中の物> {
        self.物list.first()
    }
}
