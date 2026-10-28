//! 値オブジェクト定義: 仕様シートが定義する独自型1つ分。保存の形の `valueObjects` の配列の要素である。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::値オブジェクトの基底型def::値オブジェクトの基底型Kind;

/// 値オブジェクト定義とは、仕様シートが定義する独自型1つ分の、名前と基底型と列挙の選択肢のことである。選択肢は基底型が列挙のときだけ持つ。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct 値オブジェクト定義 {
    #[serde(rename = "name")]
    名前: String,
    #[serde(rename = "baseType")]
    基底型: 値オブジェクトの基底型Kind,
    #[serde(rename = "options", default, skip_serializing_if = "Option::is_none")]
    列挙の選択肢: Option<Vec<String>>,
}

impl M不変Data for 値オブジェクト定義 {}
impl MValueObject for 値オブジェクト定義 {}

impl 値オブジェクト定義 {
    /// 名前と基底型と列挙の選択肢から作る。
    pub fn new(名前: String, 基底型: 値オブジェクトの基底型Kind, 列挙の選択肢: Option<Vec<String>>) -> Self {
        Self { 名前, 基底型, 列挙の選択肢 }
    }

    /// 独自型の名前。
    pub fn 名前(&self) -> &str {
        &self.名前
    }

    /// 土台に取る組み込みの型。
    pub fn 基底型(&self) -> 値オブジェクトの基底型Kind {
        self.基底型
    }

    /// 列挙の選択肢。無ければ無い。
    pub fn 列挙の選択肢(&self) -> Option<&[String]> {
        self.列挙の選択肢.as_deref()
    }
}
