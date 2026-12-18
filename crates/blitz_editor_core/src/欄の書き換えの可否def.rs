//! @explain 欄の書き換えの可否: インスペクターの1つの欄を、利用者が書き換えられるか、読むだけかの区別。層4は書き換えられる欄に編集の部品を、読むだけの欄に文字だけを描く。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 欄の書き換えの可否 {
    /// @explain 利用者が書き換えられる。確定した値は `欄の変更` になる。
    書き換えられる,
    /// @explain 読むだけであり、層4は編集の部品を出さない。
    読むだけ,
}

impl M不変Data for 欄の書き換えの可否 {}
impl MValueObject for 欄の書き換えの可否 {}
