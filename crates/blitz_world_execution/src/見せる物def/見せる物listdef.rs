//! ゲームが答えた順を保ち、名前が重ならない見せる物の並び。

use std::collections::BTreeSet;

use super::{見せる物, 見せる物Listの生成Error, 見せる物の名前};

/// 名前が重ならない見せる物の並び。ゲームが1回に答える。空でもよい。
#[derive(Debug, Clone, PartialEq)]
pub struct 見せる物List {
    物list: Vec<見せる物>,
}

impl blitz_design::M不変Data for 見せる物List {}
impl blitz_design::M観測結果 for 見せる物List {}

impl 見せる物List {
    /// 見せる物を1つも持たない並び。
    pub fn empty() -> Self {
        Self { 物list: Vec::new() }
    }

    /// 物の名前の重複を断り、入力の順序を保つ並びを作る。
    pub fn try_from物list(物list: Vec<見せる物>) -> Result<Self, 見せる物Listの生成Error> {
        let mut 名前set = BTreeSet::new();
        for 物 in &物list {
            if !名前set.insert(物.名前()) {
                return Err(見せる物Listの生成Error::物の名前の重複 { 物の名前: 物.名前().clone() });
            }
        }
        Ok(Self { 物list })
    }

    /// ゲームが答えた順に見せる物を貸す。
    pub fn 物list(&self) -> &[見せる物] {
        &self.物list
    }

    /// 名前の見せる物があれば貸す。
    pub fn find物(&self, 物の名前: &見せる物の名前) -> Option<&見せる物> {
        self.物list.iter().find(|物| 物.名前() == 物の名前)
    }

    /// ゲームが最初に答えた見せる物を貸す。並びが空なら `None` を返す。
    pub fn 先頭の物(&self) -> Option<&見せる物> {
        self.物list.first()
    }
}
