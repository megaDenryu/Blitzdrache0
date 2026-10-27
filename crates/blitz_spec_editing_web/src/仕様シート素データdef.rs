//! 仕様シート素データ: 1つの判別共用体に対応する仕様の1枚の通信の形。

use serde::{Deserialize, Serialize};

use crate::仕様バリアント素データdef::仕様バリアント素データ;
use crate::値オブジェクト素データdef::値オブジェクト素データ;

/// 仕様シート素データとは、1つの判別共用体に対応する仕様の1枚の、識別子とシート名と共用体名と説明と値オブジェクトと、バリアントの通信の形のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 仕様シート素データ {
    #[serde(rename = "id")]
    識別子: String,
    #[serde(rename = "name")]
    シート名: String,
    #[serde(rename = "unionName")]
    共用体名: String,
    #[serde(rename = "description")]
    説明: String,
    #[serde(rename = "valueObjects")]
    値オブジェクトlist: Vec<値オブジェクト素データ>,
    #[serde(rename = "variants")]
    バリアントlist: Vec<仕様バリアント素データ>,
}
