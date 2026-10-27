//! 値オブジェクト基底型: 仕様シートが定義する独自型が土台に取る組み込みの型の区別の、通信の形。JSON の文字列(`string`・`number`・`boolean`・`enum`)と1対1に対応する。
//! 名前と形は移植元(GameScriptingTheory)の `crates/editor_server/src/spec_repository/raw_data.rs` と同じであり、ブラウザの編集モデルを移植元から移せるようにする。
//! 道具のコアの `値オブジェクトの基底型Kind` との変換は、網羅した対応で書く。どちらかの選択肢が増えるとコンパイルが止まる。

use blitz_spec_editing_core::値オブジェクトの基底型Kind;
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

impl From<値オブジェクトの基底型Kind> for 値オブジェクト基底型 {
    fn from(基底型: 値オブジェクトの基底型Kind) -> Self {
        match 基底型 {
            値オブジェクトの基底型Kind::文字列 => Self::文字列,
            値オブジェクトの基底型Kind::数値 => Self::数値,
            値オブジェクトの基底型Kind::真偽値 => Self::真偽値,
            値オブジェクトの基底型Kind::列挙 => Self::列挙,
        }
    }
}

impl From<値オブジェクト基底型> for 値オブジェクトの基底型Kind {
    fn from(基底型: 値オブジェクト基底型) -> Self {
        match 基底型 {
            値オブジェクト基底型::文字列 => Self::文字列,
            値オブジェクト基底型::数値 => Self::数値,
            値オブジェクト基底型::真偽値 => Self::真偽値,
            値オブジェクト基底型::列挙 => Self::列挙,
        }
    }
}
