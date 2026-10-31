//! ゲームが決めた順序を保ち、所有する文字列だけでホストへ運ぶ選択肢。

use std::collections::BTreeSet;

use crate::再生の選択肢の一覧の生成errordef::再生の選択肢の一覧の生成Error;
use crate::選んだ再生の選択肢def::選んだ再生の選択肢;

/// 名前が重ならない1つ以上の選択肢。各組は、選択時に返す名前の値と、表示する説明を持つ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 再生の選択肢の一覧 {
    選択肢list: Vec<(選んだ再生の選択肢, String)>,
}

impl blitz_design::M不変Data for 再生の選択肢の一覧 {}

impl 再生の選択肢の一覧 {
    /// 空と名前の重複を拒み、入力の順序を保つ一覧を作る。
    pub fn try_from選択肢list(選択肢list: Vec<(選んだ再生の選択肢, String)>) -> Result<Self, 再生の選択肢の一覧の生成Error> {
        if 選択肢list.is_empty() {
            return Err(再生の選択肢の一覧の生成Error::空の一覧);
        }
        let mut 名前set = BTreeSet::new();
        for (選択肢, _) in &選択肢list {
            if !名前set.insert(選択肢.名前()) {
                return Err(再生の選択肢の一覧の生成Error::名前の重複 { 名前: 選択肢.名前().to_owned() });
            }
        }
        Ok(Self { 選択肢list })
    }

    /// ゲームが答えた順に、選択時に返す値と説明の組を貸す。
    pub fn 選択肢list(&self) -> &[(選んだ再生の選択肢, String)] {
        &self.選択肢list
    }
}
