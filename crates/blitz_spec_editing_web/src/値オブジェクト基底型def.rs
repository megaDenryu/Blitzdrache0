//! 値オブジェクト基底型: 仕様シートが定義する独自型が土台に取る組み込みの型の区別の、通信の形。JSON の文字列(`string`・`number`・`boolean`・`enum`)と1対1に対応する。
//! 名前と形は移植元(GameScriptingTheory)の `crates/editor_server/src/spec_repository/raw_data.rs` と同じであり、ブラウザの編集モデルを移植元から移せるようにする。

use serde::{Deserialize, Serialize};

/// 値オブジェクト基底型とは、値オブジェクト素データが土台に取る組み込みの型を、文字列・数値・真偽値・列挙の4つで表した通信の形のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum 値オブジェクト基底型 {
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
