//! 仕様カラム: 仕様バリアントが持つ列1本分。保存の形の `columns` の配列の要素である。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::{仕様カラムのキー, 仕様カラムの型の名前, 仕様カラムの接頭辞};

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
    /// 全ての欄を受け取り、1つの列を作る。欄を足すと引数が増え、作る側がコンパイルで止まる。
    pub fn new(キー: 仕様カラムのキー, 型の名前: 仕様カラムの型の名前, 接頭辞: Option<仕様カラムの接頭辞>, 列挙の選択肢: Option<Vec<String>>) -> Self {
        Self {
            キー: キー.into文字列(),
            型の名前: 型の名前.into文字列(),
            接頭辞: 接頭辞.map(仕様カラムの接頭辞::into文字列),
            列挙の選択肢,
        }
    }

    /// 新しい仕様シートの最初のバリアントが持つ、自動で番号を振る `id` の列。接頭辞は `No.` である。
    pub(crate) fn 自動採番のid列() -> Self {
        Self::new(
            仕様カラムのキー::new("id".to_owned()),
            仕様カラムの型の名前::new("autoid".to_owned()),
            Some(仕様カラムの接頭辞::new("No.".to_owned())),
            None,
        )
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
