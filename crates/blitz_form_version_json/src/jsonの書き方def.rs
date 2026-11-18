//! JSONの書き方: 保存の形のバージョンを付けて書くときの、JSON の整え方の選択肢。

use blitz_design::{MValueObject, M不変Data};

/// JSON の書き方とは、保存の形のバージョンの欄を付けて書くときの、JSON の整え方の選択肢のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JSONの書き方 {
    /// 字下げと改行で整えた JSON。
    整形,
    /// 改行を含まない1行の JSON の末尾に、改行を1つ付けた形。
    改行つき1行,
}

impl M不変Data for JSONの書き方 {}
impl MValueObject for JSONの書き方 {}
