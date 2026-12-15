//! 通信で運ぶ、自動保存の有無の表記。層3の `自動保存の有無` を、通信の形(JSON の文字列)へ変換した値である。層3は serde を持たないため、Web の契約が対応する型を持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::自動保存の有無;
use serde::{Deserialize, Serialize};

/// 自動保存の有無の表記とは、ブラウザと Web の契約がやり取りする、ファイルの項目に復旧の候補になる自動保存のファイルがあるかの、無い・ある・元のファイルが無いの3つの場合のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum 自動保存の有無の表記 {
    /// 自動保存のファイルが無い。
    無い,
    /// 元のファイルがあり、復旧の候補になる自動保存のファイルもある。
    ある,
    /// 復旧の候補になる自動保存のファイルだけがあり、元のファイルが無い。
    元のファイルが無い,
}

impl M不変Data for 自動保存の有無の表記 {}
impl MValueObject for 自動保存の有無の表記 {}

impl 自動保存の有無の表記 {
    /// 層3の自動保存の有無を、通信の表記へ写す。
    pub fn from自動保存の有無(有無: 自動保存の有無) -> Self {
        match 有無 {
            自動保存の有無::無い => Self::無い,
            自動保存の有無::ある => Self::ある,
            自動保存の有無::元のファイルが無い => Self::元のファイルが無い,
        }
    }
}
