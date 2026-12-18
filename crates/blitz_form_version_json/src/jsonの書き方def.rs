//! @explain JSONの書き方: 保存の形のバージョンを付けて書くときの、JSON の整え方の選択肢。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JSONの書き方 {
    整形,
    改行つき1行,
}

impl M不変Data for JSONの書き方 {}
impl MValueObject for JSONの書き方 {}
