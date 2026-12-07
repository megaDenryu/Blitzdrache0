//! バージョンつきで書く形: バージョンの欄と本体を JSON の最上位に並べて出力するための、書き出し専用の構造体。

use serde::Serialize;

use crate::バージョンの欄def::バージョンの欄;

/// バージョンつきで書く形とは、バージョンの欄と本体を JSON の最上位に並べて出力するための書き出し専用の構造体である。
#[derive(Serialize)]
pub(crate) struct バージョンつきで書く形<'a, 形> {
    #[serde(flatten)]
    pub(crate) バージョン: バージョンの欄,
    #[serde(flatten)]
    pub(crate) 本体: &'a 形,
}
