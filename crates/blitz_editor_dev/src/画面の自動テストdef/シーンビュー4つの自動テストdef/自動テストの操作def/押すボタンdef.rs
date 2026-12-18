//! @explain 押すボタン: シーンビュー4つの自動テストの操作が、開いているシーンビューの右上の映し方と描き方のボタンを人が押したときと同じ選ぶ操作で押す、1つのボタン。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor::起動の入口::{シーンビューへの操作, 開発用の起動が行わせる操作};
use blitz_editor_view::{シーンビューの番号, 映し方と描き方を選ぶ操作};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 押すボタン {
    番号: シーンビューの番号,
    操作: 映し方と描き方を選ぶ操作,
}

impl M不変Data for 押すボタン {}
impl MValueObject for 押すボタン {}

impl 押すボタン {
    pub(super) fn new(番号: シーンビューの番号, 操作: 映し方と描き方を選ぶ操作) -> Self {
        Self { 番号, 操作 }
    }

    /// @explain @contract このボタンを、置いたシーンビューの右上のボタンを押したときと同じ選ぶ操作でそのシーンビューへ当てる入口の操作。エディターは、そのシーンビューが開いていなければ何もしない。
    pub(crate) fn to入口の操作(&self) -> 開発用の起動が行わせる操作 {
        開発用の起動が行わせる操作::シーンビューへ当てる(self.番号, シーンビューへの操作::映し方と描き方を選ぶ(self.操作))
    }
}
