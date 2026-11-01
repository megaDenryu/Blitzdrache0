//! 再生中のゲームがインスペクターへ見せる、名前を付けた状態のまとまり。所有する値だけを持ち、ゲームのDLLの中を指す値を含めない。

#[path = "見せる物def/見せる物listdef.rs"]
mod 見せる物listdef;
#[path = "見せる物def/見せる物listの生成errordef.rs"]
mod 見せる物listの生成errordef;
#[path = "見せる物def/見せる物の名前def.rs"]
mod 見せる物の名前def;
#[path = "見せる物def/見せる物の生成errordef.rs"]
mod 見せる物の生成errordef;

pub use 見せる物listdef::見せる物List;
pub use 見せる物listの生成errordef::見せる物Listの生成Error;
pub use 見せる物の名前def::見せる物の名前;
pub use 見せる物の生成errordef::見せる物の生成Error;

use std::collections::BTreeSet;

use crate::見せる欄def::{見せる欄, 見せる欄の名前, 見せる欄の指し先};

/// 名前と、名前が重ならない見せる欄の並びを持つ、見せる物1つ。
#[derive(Debug, Clone, PartialEq)]
pub struct 見せる物 {
    名前: 見せる物の名前,
    欄list: Vec<見せる欄>,
}

impl blitz_design::M不変Data for 見せる物 {}

impl 見せる物 {
    /// 名前と欄の並びから見せる物を作る。欄の名前が重なれば断り、欄の順序を保つ。
    pub fn try_from名前と欄list(名前: 見せる物の名前, 欄list: Vec<見せる欄>) -> Result<Self, 見せる物の生成Error> {
        let mut 名前set = BTreeSet::new();
        for 欄 in &欄list {
            if !名前set.insert(欄.名前()) {
                return Err(見せる物の生成Error::欄の名前の重複 {
                    指し先: 見せる欄の指し先::from物の名前と欄の名前(名前, 欄.名前().clone()),
                });
            }
        }
        Ok(Self { 名前, 欄list })
    }

    /// 見せる物の名前を貸す。
    pub fn 名前(&self) -> &見せる物の名前 {
        &self.名前
    }

    /// ゲームが答えた順に見せる欄を貸す。
    pub fn 欄list(&self) -> &[見せる欄] {
        &self.欄list
    }

    /// 名前の見せる欄があれば貸す。
    pub fn find欄(&self, 欄の名前: &見せる欄の名前) -> Option<&見せる欄> {
        self.欄list.iter().find(|欄| 欄.名前() == 欄の名前)
    }
}
