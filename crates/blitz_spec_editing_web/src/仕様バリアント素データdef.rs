//! 仕様バリアント素データ: 判別共用体の枝1つ分の通信の形。

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::仕様カラム素データdef::仕様カラム素データ;

/// 仕様バリアント素データとは、判別共用体の枝1つ分の、タグと列と行の通信の形のことである。行は列のキーから文字列の値への対応である。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 仕様バリアント素データ {
    #[serde(rename = "tag")]
    タグ: String,
    #[serde(rename = "columns")]
    カラムlist: Vec<仕様カラム素データ>,
    #[serde(rename = "rows")]
    行list: Vec<BTreeMap<String, String>>,
}
