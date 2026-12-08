//! 仕様バリアント素データ: 判別共用体の選択肢1つ分の通信の形。道具のコアの `仕様バリアント` と、型付きで相互に写す。

use std::collections::BTreeMap;

use blitz_spec_editing_core::仕様バリアント;
use serde::{Deserialize, Serialize};

use crate::仕様カラム素データdef::仕様カラム素データ;

/// 仕様バリアント素データとは、判別共用体の選択肢1つ分の、タグと列と行の通信の形のことである。行は列のキーから文字列の値への対応である。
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

impl 仕様バリアント素データ {
    pub(crate) fn from仕様バリアント(バリアント: &仕様バリアント) -> Self {
        Self {
            タグ: バリアント.タグ().to_owned(),
            カラムlist: バリアント.カラムlist().iter().map(仕様カラム素データ::from仕様カラム).collect(),
            行list: バリアント.行list().to_vec(),
        }
    }

    // 欄を全部取り出して作る。素データの欄が増えると、ここで取り出しが足りずコンパイルが止まる。
    pub(crate) fn into仕様バリアント(self) -> 仕様バリアント {
        let Self { タグ, カラムlist, 行list } = self;
        仕様バリアント::new(タグ, カラムlist.into_iter().map(仕様カラム素データ::into仕様カラム).collect(), 行list)
    }
}
