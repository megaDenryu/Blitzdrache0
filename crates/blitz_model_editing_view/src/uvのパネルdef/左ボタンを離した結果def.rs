//! @explain @contract 左ボタンを離した結果: UV のパネルの欄で左ボタンを離したときの、新しい選択の値と、UV を動かすコマンドを求めるかの区別。
//! 離したときには、拾って選択を置き換えるか、選んだ面の角の UV を動かすコマンドを求めるか、何もしない。どの場合も、ドラッグの途中の値は捨てた新しい選択が決まるため、結果は新しい選択を必ず持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::形Command;

use super::選んだuvの層と面の角の選択def::選んだUVの層と面の角の選択;

/// @proof 左ボタンを離した結果とは、左ボタンを離した後の選択の値だけが変わったか、それに加えて選んだ層へ UV を動かすコマンドを求めるかの区別のことである。
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum 左ボタンを離した結果 {
    選択だけ変わった(選んだUVの層と面の角の選択), // 拾って選択を置き換えたか、何もしなかった
    UVを動かす { 選択: 選んだUVの層と面の角の選択, コマンド: 形Command },
}

impl M不変Data for 左ボタンを離した結果 {}
impl MValueObject for 左ボタンを離した結果 {}
