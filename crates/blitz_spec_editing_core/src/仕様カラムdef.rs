//! 仕様カラム: 仕様バリアントが持つ列1本分。保存の形の `columns` の配列の要素である。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// 仕様カラムとは、仕様バリアントが持つ列1本分の、キーと型の名前と接頭辞と列挙の選択肢のことである。
/// 型の名前は、組み込みの型の名前か、同じ仕様シートが定義する値オブジェクトの名前のどちらかである。どちらかの区別は、形の検証では見ない(編集の道具が読むときに付ける)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 仕様カラム {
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
    /// 全ての欄を名前付きで受け取り、1つの列を作る。
    pub fn from全ての欄(欄: crate::仕様カラムの欄Parameter) -> Self {
        let crate::仕様カラムの欄Parameter {
            キー, 型の名前, 接頭辞, 列挙の選択肢
        } = 欄;
        Self {
            キー, 型の名前, 接頭辞, 列挙の選択肢
        }
    }

    /// 新しい仕様シートの最初のバリアントが持つ、自動で番号を振る `id` の列。接頭辞は `No.` である。
    pub(crate) fn 自動採番のid列() -> Self {
        Self::from全ての欄(crate::仕様カラムの欄Parameter {
            キー: "id".to_owned(),
            型の名前: "autoid".to_owned(),
            接頭辞: Some("No.".to_owned()),
            列挙の選択肢: None,
        })
    }

    /// 列のキー。
    pub fn キー(&self) -> &str {
        &self.キー
    }

    /// 列の型の名前。
    pub fn 型の名前(&self) -> &str {
        &self.型の名前
    }

    /// 列の接頭辞。無ければ無い。
    pub fn 接頭辞(&self) -> Option<&str> {
        self.接頭辞.as_deref()
    }

    /// 列挙の選択肢。無ければ無い。
    pub fn 列挙の選択肢(&self) -> Option<&[String]> {
        self.列挙の選択肢.as_deref()
    }
}
