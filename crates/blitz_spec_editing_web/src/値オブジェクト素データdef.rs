//! 値オブジェクト素データ: 仕様シートが定義する独自型1つ分の通信の形。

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
