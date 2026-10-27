//! 仕様カラム: 仕様バリアントが持つ列1本分。保存の形の `columns` の配列の要素である。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// 仕様カラムとは、仕様バリアントが持つ列1本分の、キーと型の名前と接頭辞と列挙の選択肢のことである。
/// 型の名前は、組み込みの型の名前か、同じ仕様シートが定義する値オブジェクトの名前のどちらかである。どちらかの区別は、形の検証では見ない(編集の道具が読むときに付ける)。
/// 作り方は既定の値(キーも型の名前も空、接頭辞も選択肢も無し)から `with〜` で1つずつ置き換える。同じ文字列の欄が2つあり、位置の引数にすると取り違えを型が止めないためである。
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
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
    /// 新しい仕様シートの最初のバリアントが持つ、自動で番号を振る `id` の列。接頭辞は `No.` である。
    pub(crate) fn 自動採番のid列() -> Self {
        Self::default().withキー("id".to_owned()).with型の名前("autoid".to_owned()).with接頭辞(Some("No.".to_owned()))
    }

    /// キーを置き換えた列。
    #[must_use]
    pub fn withキー(self, キー: String) -> Self {
        Self { キー, ..self }
    }

    /// 型の名前を置き換えた列。
    #[must_use]
    pub fn with型の名前(self, 型の名前: String) -> Self {
        Self { 型の名前, ..self }
    }

    /// 接頭辞を置き換えた列。
    #[must_use]
    pub fn with接頭辞(self, 接頭辞: Option<String>) -> Self {
        Self { 接頭辞, ..self }
    }

    /// 列挙の選択肢を置き換えた列。
    #[must_use]
    pub fn with列挙の選択肢(self, 列挙の選択肢: Option<Vec<String>>) -> Self {
        Self { 列挙の選択肢, ..self }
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
