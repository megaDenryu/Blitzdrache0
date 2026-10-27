//! 仕様カラム素データ: 仕様バリアントが持つ列1本分の通信の形。

use serde::{Deserialize, Serialize};

/// 仕様カラム素データとは、仕様バリアントが持つ列1本分の、キーと型の名前と接頭辞と列挙の選択肢の通信の形のことである。
/// 型の名前は、組み込みの型の名前か、同じシートが定義する値オブジェクトの名前のどちらかである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 仕様カラム素データ {
    #[serde(rename = "key")]
    キー: String,
    #[serde(rename = "type")]
    型の名前: String,
    #[serde(rename = "prefix", default, skip_serializing_if = "Option::is_none")]
    接頭辞: Option<String>,
    #[serde(rename = "options", default, skip_serializing_if = "Option::is_none")]
    列挙の選択肢: Option<Vec<String>>,
}
