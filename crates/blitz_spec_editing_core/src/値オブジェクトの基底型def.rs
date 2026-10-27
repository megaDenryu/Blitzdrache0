//! 値オブジェクトの基底型: 仕様シートが定義する独自型(値オブジェクト)が土台に取る、組み込みの型の区別。保存の形の `baseType` の欄の4つの文字列と1対1に対応する。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

/// 値オブジェクトの基底型Kindとは、値オブジェクト定義が土台に取る組み込みの型を、文字列・数値・真偽値・列挙の4つで数え上げたもののことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum 値オブジェクトの基底型Kind {
    /// 文字列。
    #[serde(rename = "string")]
    文字列,
    /// 数値。
    #[serde(rename = "number")]
    数値,
    /// 真偽値。
    #[serde(rename = "boolean")]
    真偽値,
    /// 選択肢のうちの1つ。
    #[serde(rename = "enum")]
    列挙,
}

impl M不変Data for 値オブジェクトの基底型Kind {}
impl MValueObject for 値オブジェクトの基底型Kind {}
