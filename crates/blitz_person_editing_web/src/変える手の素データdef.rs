//! 変える手の素データ: 動機の変える手1件の通信の形。

use blitz_person_editing_core::変える手;
use serde::Serialize;

use crate::変える手の素データkind::変える手の素データKind;

/// 変える手の素データとは、ブラウザへ送る、動機の変える手1件の種類と中身のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 変える手の素データ {
    種類: 変える手の素データKind,
    中身: String,
}

impl 変える手の素データ {
    pub(crate) fn from変える手(手: &変える手) -> Self {
        Self {
            種類: 変える手の素データKind::from変える手kind(手.種類()),
            中身: 手.中身().文字列().to_string(),
        }
    }
}
