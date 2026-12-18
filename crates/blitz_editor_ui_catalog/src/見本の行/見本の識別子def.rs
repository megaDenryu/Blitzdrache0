//! @explain @purpose 見本の識別子: マスに置く見本の部品へ渡す、画面の中で重ならない識別子。

use blitz_design::{MValueObject, M不変Data};

use super::マスの鍵def::マスの鍵;

/// @explain @purpose @contract 見本の識別子とは、マスに置く見本の部品を、画面の中で見分ける識別子のことである。SengenEgui の部品のうち、識別子が要る部品(選択欄・スクロール・格子・折り畳み見出し・パネルを並べる容器)へ渡す。
/// 1つのマスに識別子が要る部品は1つだけなので、マスの行と状態から作る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 見本の識別子 {
    文字列: String,
}
impl M不変Data for 見本の識別子 {}
impl MValueObject for 見本の識別子 {}

impl 見本の識別子 {
    /// @contract @explain マスの行と状態から作る。マスごとに別の値になる。
    pub(super) fn fromマスの鍵(鍵: マスの鍵) -> Self {
        Self {
            文字列: format!("見本-{}-{}", 鍵.行().名前(), 鍵.状態().名前()),
        }
    }
}

impl From<見本の識別子> for String {
    fn from(識別子: 見本の識別子) -> Self {
        識別子.文字列
    }
}
