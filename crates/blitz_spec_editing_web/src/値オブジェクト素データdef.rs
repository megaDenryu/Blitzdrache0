//! 値オブジェクト素データ: 仕様シートが定義する独自型1つ分の通信の形。道具のコアの `値オブジェクト定義` と、型付きで相互に写す。

use blitz_spec_editing_core::値オブジェクト定義;
use serde::{Deserialize, Serialize};

use crate::値オブジェクト基底型def::値オブジェクト基底型;

/// 値オブジェクト素データとは、仕様シートが定義する独自型1つ分の、名前と基底型と列挙の選択肢の通信の形のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 値オブジェクト素データ {
    #[serde(rename = "name")]
    名前: String,
    #[serde(rename = "baseType")]
    基底型: 値オブジェクト基底型,
    #[serde(rename = "options", default, skip_serializing_if = "Option::is_none")]
    列挙の選択肢: Option<Vec<String>>,
}

impl 値オブジェクト素データ {
    pub(crate) fn from値オブジェクト定義(定義: &値オブジェクト定義) -> Self {
        Self {
            名前: 定義.名前().to_owned(),
            基底型: 定義.基底型().into(),
            列挙の選択肢: 定義.列挙の選択肢().map(<[String]>::to_vec),
        }
    }

    // 欄を全部取り出して作る。素データの欄が増えると、ここで取り出しが足りずコンパイルが止まる。
    pub(crate) fn into値オブジェクト定義(self) -> 値オブジェクト定義 {
        let Self { 名前, 基底型, 列挙の選択肢 } = self;
        値オブジェクト定義::new(名前, 基底型.into(), 列挙の選択肢)
    }
}
