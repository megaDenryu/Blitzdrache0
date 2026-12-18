//! @explain @contract ゲームのコンポーネントの記述: 目録に載る、ゲームのコンポーネント1つの不変の識別子と名前と欄の記述の列。欄の名前と旧名が重ならないことを、作るときに検査する。

#[path = "ゲームのコンポーネントの記述def/ゲームのコンポーネントの記述の素データdef.rs"]
mod ゲームのコンポーネントの記述の素データdef;

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};

use super::欄の名前が重ならないことの検査::check欄の名前が重ならない;
use crate::{ゲームのコンポーネントの不変の識別子, コンポーネントの欄の値, 型とコンポーネントの記述の生成Error, 型の名前, 欄の名前, 欄の記述};
pub(crate) use ゲームのコンポーネントの記述の素データdef::ゲームのコンポーネントの記述の素データ;

#[derive(Debug, Clone, PartialEq)]
pub struct ゲームのコンポーネントの記述 {
    識別子: ゲームのコンポーネントの不変の識別子,
    名前: 型の名前,
    欄の記述list: Vec<欄の記述>, // struct の欄の順
}

impl M不変Data for ゲームのコンポーネントの記述 {}
impl MValueObject for ゲームのコンポーネントの記述 {}

impl ゲームのコンポーネントの記述 {
    /// @explain @contract 識別子と名前と欄の記述の列から作る。欄の名前と旧名に同じ名前が2つあればエラーを返す。
    pub fn try_from識別子と名前と欄の記述list(
        識別子: ゲームのコンポーネントの不変の識別子, 名前: 型の名前, 欄の記述list: Vec<欄の記述>
    ) -> Result<Self, 型とコンポーネントの記述の生成Error> {
        check欄の名前が重ならない(欄の記述list.iter().flat_map(|欄| 欄.名前と旧名().iter名前と旧名()))?;
        Ok(Self { 識別子, 名前, 欄の記述list })
    }

    pub fn 識別子(&self) -> &ゲームのコンポーネントの不変の識別子 {
        &self.識別子
    }

    /// @explain 利用者へ見せる名前。
    pub fn 名前(&self) -> &型の名前 {
        &self.名前
    }

    /// @explain 欄の記述を struct の欄の順に並べた列。
    pub fn 欄の記述list(&self) -> &[欄の記述] {
        &self.欄の記述list
    }

    /// @explain @contract @see 全部の欄を、今の名前を鍵にして既定値で埋めた表。「既定値で追加」で、画面がコンポーネントを付けるコマンドの値にする(契約B2)。旧名は鍵にしない。
    pub fn to既定値で埋めた欄の値map(&self) -> BTreeMap<欄の名前, コンポーネントの欄の値> {
        self.欄の記述list.iter().map(|欄| (欄.名前と旧名().名前().clone(), 欄.値の記述().既定値())).collect()
    }

    /// @explain 名前が今の名前か旧名に当たる欄の記述。どれにも当たらなければ無い。
    pub fn find欄の記述(&self, 名前: &欄の名前) -> Option<&欄の記述> {
        self.欄の記述list.iter().find(|欄| 欄.名前と旧名().名前または旧名に当たるか(名前))
    }
}
