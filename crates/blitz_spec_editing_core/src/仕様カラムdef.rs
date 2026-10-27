//! 仕様カラム: 仕様バリアントが持つ列1本分。保存の形の `columns` の配列の要素である。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// 仕様カラムとは、仕様バリアントが持つ列1本分の、キーと型の名前と接頭辞と列挙の選択肢のことである。
/// 型の名前は、組み込みの型の名前か、同じ仕様シートが定義する値オブジェクトの名前のどちらかである。どちらかの区別は、形の検証では見ない(編集の道具が読むときに付ける)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct 仕様カラム {
    #[serde(rename = "key")]
    キー: String,
    #[serde(rename = "type")]
    型の名前: String,
    #[serde(rename = "prefix", default, skip_serializing_if = "Option::is_none")]
    接頭辞: Option<String>,
    #[serde(rename = "options", default, skip_serializing_if = "Option::is_none")]
    列挙の選択肢: Option<Vec<String>>,
}

impl M不変Data for 仕様カラム {}
impl MValueObject for 仕様カラム {}

impl 仕様カラム {
    /// 新しい仕様シートの最初のバリアントが持つ、自動で番号を振る `id` の列。接頭辞は `No.` である。
    pub(crate) fn 自動採番のid列() -> Self {
        Self {
            キー: "id".to_owned(),
            型の名前: "autoid".to_owned(),
            接頭辞: Some("No.".to_owned()),
            列挙の選択肢: None,
        }
    }
}
