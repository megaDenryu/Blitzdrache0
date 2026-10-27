//! 仕様バリアント: 判別共用体の枝1つ分。保存の形の `variants` の配列の要素である。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::仕様カラムdef::仕様カラム;

/// 仕様バリアントとは、判別共用体の枝1つ分の、タグと列と行のことである。行は列のキーから文字列の値への対応であり、行は識別子を持たない。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct 仕様バリアント {
    #[serde(rename = "tag")]
    タグ: String,
    #[serde(rename = "columns")]
    カラムlist: Vec<仕様カラム>,
    #[serde(rename = "rows")]
    行list: Vec<BTreeMap<String, String>>,
}

impl M不変Data for 仕様バリアント {}
impl MValueObject for 仕様バリアント {}

impl 仕様バリアント {
    /// 新しい仕様シートの最初のバリアント。タグは `DefaultVariant` であり、自動採番の `id` の列を1つ持ち、行は無い。
    pub(crate) fn 最初のバリアント() -> Self {
        Self {
            タグ: "DefaultVariant".to_owned(),
            カラムlist: vec![仕様カラム::自動採番のid列()],
            行list: Vec::new(),
        }
    }
}
