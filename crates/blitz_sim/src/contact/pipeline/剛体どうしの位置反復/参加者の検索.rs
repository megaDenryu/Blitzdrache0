//! @explain @purpose 剛体どうしの接触点集合の1回反復が読み書きする、台帳からの剛体の検索と動的剛体の予測の読み書き。
//! 親モジュール(`剛体どうしの位置反復`)から分けているのは、こちらが名前の付く入力と出力を持つ独立した
//! 工程であり、呼び出し元が中身(配列添字での探索)を知らずに呼べるためである。

use super::super::細分の予測::細分の動的剛体;
use crate::contact::pipeline::接触の工程error::接触の工程Error;
use crate::剛体の状態と作用::{剛体, 剛体の操作Error, 剛体の識別子};

pub(super) fn try_台帳から検索する(剛体list: &[剛体], 識別子: 剛体の識別子) -> Result<&剛体, 接触の工程Error> {
    Ok(剛体list.get(識別子.配列添字()).ok_or(剛体の操作Error::剛体が登録されていない { 識別子 })?)
}

// @contract @explain 起きている動的剛体だけがこの細分の予測を持つ。
pub(super) fn find予測(動的剛体list: &[細分の動的剛体], 識別子: 剛体の識別子) -> Option<crate::剛体のxpbd::予測の状態> {
    動的剛体list.iter().find(|剛体| 剛体.識別子 == 識別子).map(|剛体| 剛体.予測)
}

pub(super) fn 予測を書き戻す(動的剛体list: &mut [細分の動的剛体], 識別子: 剛体の識別子, 予測: Option<crate::剛体のxpbd::予測の状態>) {
    let (Some(予測), Some(対象)) = (予測, 動的剛体list.iter_mut().find(|剛体| 剛体.識別子 == 識別子)) else {
        return;
    };
    対象.予測 = 予測;
}
