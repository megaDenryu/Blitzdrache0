//! ゲームの物の型の記述: 目録に載る、型1つの不変の識別子・名前・欄の列・実装する trait の識別子の列。欄の名前と旧名が重ならないことを、作るときに検査する。

#[path = "ゲームの物の型の記述def/ゲームの物の型の記述の素データdef.rs"]
mod ゲームの物の型の記述の素データdef;

use blitz_design::{MValueObject, M不変Data};

use super::欄の名前が重ならないことの検査::check欄の名前が重ならない;
use crate::{ゲームの物のtraitの不変の識別子, ゲームの物の型の不変の識別子, ゲームの物の型の欄, 型とコンポーネントの記述の生成Error, 型の名前, 欄の名前};
pub(crate) use ゲームの物の型の記述の素データdef::ゲームの物の型の記述の素データ;

/// ゲームの物の型の記述とは、目録に載る、ゲームの物の型1つの不変の識別子と名前、欄の列、実装する trait の識別子の列の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ゲームの物の型の記述 {
    識別子: ゲームの物の型の不変の識別子,
    名前: 型の名前,
    欄list: Vec<ゲームの物の型の欄>, // struct の欄の順
    実装するtraitの識別子list: Vec<ゲームの物のtraitの不変の識別子>,
}

impl M不変Data for ゲームの物の型の記述 {}
impl MValueObject for ゲームの物の型の記述 {}

impl ゲームの物の型の記述 {
    /// 識別子・名前・欄と、実装する trait の識別子の列から作る。欄の名前と旧名に同じ名前が2つあればエラーを返す。
    pub fn try_from識別子と名前と欄list(
        識別子: ゲームの物の型の不変の識別子,
        名前: 型の名前,
        欄list: Vec<ゲームの物の型の欄>,
        実装するtraitの識別子list: Vec<ゲームの物のtraitの不変の識別子>,
    ) -> Result<Self, 型とコンポーネントの記述の生成Error> {
        check欄の名前が重ならない(欄list.iter().flat_map(|欄| 欄.名前と旧名().iter名前と旧名()))?;
        Ok(Self {
            識別子,
            名前,
            欄list,
            実装するtraitの識別子list,
        })
    }

    /// 不変の識別子。
    pub fn 識別子(&self) -> &ゲームの物の型の不変の識別子 {
        &self.識別子
    }

    /// 利用者へ見せる名前。
    pub fn 名前(&self) -> &型の名前 {
        &self.名前
    }

    /// 欄を struct の欄の順に並べた列。
    pub fn 欄list(&self) -> &[ゲームの物の型の欄] {
        &self.欄list
    }

    /// 型の属性に書いた順の、実装する trait の識別子。
    pub fn 実装するtraitの識別子list(&self) -> &[ゲームの物のtraitの不変の識別子] {
        &self.実装するtraitの識別子list
    }

    /// 名前が今の名前か旧名に当たる欄。どれにも当たらなければ無い。
    pub fn find欄(&self, 名前: &欄の名前) -> Option<&ゲームの物の型の欄> {
        self.欄list.iter().find(|欄| 欄.名前と旧名().名前または旧名に当たるか(名前))
    }
}
