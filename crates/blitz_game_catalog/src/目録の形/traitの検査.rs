//! @explain @contract 目録を作るとき、trait の識別子と名前が重ならず、型が実装を宣言した trait が目録に載ることを検査する。

use std::collections::BTreeSet;

use crate::{ゲームの物のtraitの記述, ゲームの物の型の記述, 目録の生成Error};

pub(super) fn check_traitの記述(traitの記述list: &[ゲームの物のtraitの記述], 型の記述list: &[ゲームの物の型の記述]) -> Result<(), 目録の生成Error> {
    let mut 識別子set = BTreeSet::new();
    let mut 名前set = BTreeSet::new();
    for 記述 in traitの記述list {
        if !識別子set.insert(記述.識別子()) {
            return Err(目録の生成Error::ゲームの物のtraitの識別子が重なる(記述.識別子().clone()));
        }
        if !名前set.insert(記述.名前()) {
            return Err(目録の生成Error::ゲームの物のtraitの名前が重なる(記述.名前().clone()));
        }
    }
    for 型の記述 in 型の記述list {
        for 識別子 in 型の記述.実装するtraitの識別子list() {
            if !識別子set.contains(識別子) {
                return Err(目録の生成Error::型が目録に無いtraitを実装する {
                    型: 型の記述.識別子().clone(),
                    実装するtrait: 識別子.clone(),
                });
            }
        }
    }
    Ok(())
}
