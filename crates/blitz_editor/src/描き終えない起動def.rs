//! 本番の入口は、描き終えた値を選択肢の無い列挙で表す。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::絶対ディレクトリパス;
use blitz_render::レンダラーの観測;

use crate::ウインドウのある起動def::ウインドウのある起動;
use crate::エディターの動作の種類def::エディターの動作Kind;
use crate::エディターの描画エラーdef::エディターの描画Error;
use crate::入口ごとのウィンドウの値def::入口ごとのウィンドウの値;
use crate::起動の入口::描画を終えた材料;

/// 描き終えない起動とは、本番の入口では描き終えた値が生まれないことを表す列挙である。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum 描き終えない起動 {}

impl M不変Data for 描き終えない起動 {}
impl MValueObject for 描き終えない起動 {}

impl 入口ごとのウィンドウの値 for 描き終えない起動 {
    type 開く前の指定 = 絶対ディレクトリパス;

    fn intoウインドウのある起動(フォルダー: Self::開く前の指定) -> ウインドウのある起動 {
        ウインドウのある起動::編集する(フォルダー)
    }

    fn try_描き終えた値(_: &mut エディターの動作Kind, _: 描画を終えた材料, _: レンダラーの観測<'_>) -> Result<Option<Self>, エディターの描画Error> {
        Ok(None)
    }
}
