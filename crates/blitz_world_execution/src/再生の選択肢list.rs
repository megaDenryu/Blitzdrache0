//! @explain ゲームが決めた順序を保ち、名前と説明の項目だけでホストへ運ぶ選択肢。

use std::collections::BTreeSet;

use crate::再生の選択肢listの生成error::再生の選択肢Listの生成Error;
use crate::再生の選択肢の項目def::再生の選択肢の項目;

/// @explain @contract 名前が重ならない1つ以上の選択肢の項目。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 再生の選択肢List {
    項目list: Vec<再生の選択肢の項目>,
}

impl blitz_design::M不変Data for 再生の選択肢List {}

impl 再生の選択肢List {
    /// @explain @contract 空と名前の重複を断り、入力の順序を保つListを作る。
    pub fn try_from項目list(項目list: Vec<再生の選択肢の項目>) -> Result<Self, 再生の選択肢Listの生成Error> {
        if 項目list.is_empty() {
            return Err(再生の選択肢Listの生成Error::空の項目list);
        }
        let mut 名前set = BTreeSet::new();
        for 項目 in &項目list {
            if !名前set.insert(項目.名前()) {
                return Err(再生の選択肢Listの生成Error::名前の重複 { 名前: 項目.名前().名前().to_owned() });
            }
        }
        Ok(Self { 項目list })
    }

    /// @explain ゲームが答えた順に項目を貸す。
    pub fn 項目list(&self) -> &[再生の選択肢の項目] {
        &self.項目list
    }
}
