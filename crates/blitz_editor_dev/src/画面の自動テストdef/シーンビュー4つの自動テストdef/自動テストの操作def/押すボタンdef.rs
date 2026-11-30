//! 押すボタン: シーンビュー4つの自動テストの操作が、開いているシーンビューの右上の映し方と描き方のボタンを人が押したときと同じ選ぶ操作で押す、1つのボタン。

use blitz_design::{MValueObject, M不変Data};
use blitz_display::アプリのウインドウdef::アプリのウインドウ;
use blitz_editor_view::{シーンビューの番号, 映し方と描き方を選ぶ操作};

use crate::シーンビューdef::シーンビューの描き方の変更Error;
use crate::開いているシーンビューの管理def::開いているシーンビューMap;

/// 押すボタンとは、映し方と描き方を選ぶ操作と、それを当てるシーンビューの番号の組のことである。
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

    /// このボタンを、置いたシーンビューの右上のボタンを押したときと同じ選ぶ操作で、開いているシーンビューへ当てる。そのシーンビューが開いていなければ何もしない。
    pub(crate) fn try_apply開いているシーンビューへ(&self, 開いている: &mut 開いているシーンビューMap, 表示: &mut アプリのウインドウ) -> Result<(), シーンビューの描き方の変更Error> {
        開いている.try_apply映し方と描き方を選ぶ操作(self.番号, self.操作, 表示)
    }
}
