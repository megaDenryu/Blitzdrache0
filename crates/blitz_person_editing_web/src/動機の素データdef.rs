//! @explain 動機の素データ: 人物のプロフィールの動機の通信の形。

use blitz_person_editing_core::動機;
use serde::Serialize;

use crate::変える手の素データdef::変える手の素データ;

/// @explain 動機の素データとは、ブラウザへ送る、動機の核と、核を変える手の List(書いた順)のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 動機の素データ {
    核: String,
    変える手list: Vec<変える手の素データ>,
}

impl 動機の素データ {
    pub(crate) fn from動機(動機: &動機) -> Self {
        Self {
            核: 動機.核().文字列().to_string(),
            変える手list: 動機.変える手list().iter().map(変える手の素データ::from変える手).collect(),
        }
    }
}
