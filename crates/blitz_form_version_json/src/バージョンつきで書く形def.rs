//! @explain バージョンつきで書く形: バージョンの欄と本体を JSON の最上位に並べて書くための、書く側だけの形。

use serde::Serialize;

use crate::バージョンの欄def::バージョンの欄;

/// @explain バージョンつきで書く形とは、バージョンの欄と本体を JSON の最上位に並べて書くための、書く側だけの形のことである。
#[derive(Serialize)]
pub(crate) struct バージョンつきで書く形<'a, 形> {
    #[serde(flatten)]
    pub(crate) バージョン: バージョンの欄,
    #[serde(flatten)]
    pub(crate) 本体: &'a 形,
}
