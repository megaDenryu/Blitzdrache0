//! @proof カタログの画面の応答: 画面の木が描画1回で通知する応答。

use blitz_design::{MValueObject, M不変Data};

use crate::カタログの操作def::カタログの操作;

/// @proof @purpose カタログの画面の応答とは、画面の木が描画1回で通知する、受け手へ求める操作か、見本の部品に触れたことかの区別のことである。
/// 見本の部品の値は描画のたびに固定して組むため、見本の部品に触れても何も変わらない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum カタログの画面の応答 {
    操作(カタログの操作),
    /// @explain @contract 見本の部品に触れた(押した・入力した・値を動かした)。見た目を見るために触れただけであり、何も変えない。
    見本の部品に触れた,
}
impl M不変Data for カタログの画面の応答 {}
impl MValueObject for カタログの画面の応答 {}

impl カタログの画面の応答 {
    /// @explain @contract 受け手へ求める操作だけを取り出す。見本の部品に触れたことは操作にならない。
    pub(crate) fn into操作(self) -> Option<カタログの操作> {
        match self {
            Self::操作(操作) => Some(操作),
            Self::見本の部品に触れた => None,
        }
    }
}
