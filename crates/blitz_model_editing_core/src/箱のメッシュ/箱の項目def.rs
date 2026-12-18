//! @explain 箱の項目: 元の形の層の欄に並べる、箱の寸法の項目1つ。軸ごとの長さと分割数である。

use std::borrow::Cow;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;

use crate::箱の寸法の項目;

/// @explain 箱の項目とは、元の形の層の欄に並べる、箱の軸ごとの長さか分割数の項目1つのことである。軸(幅・奥行き・高さ)ごとに、長さと分割数の2つの項目がある。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 箱の項目 {
    長さ(箱の寸法の項目),
    分割数(箱の寸法の項目),
}

impl M不変Data for 箱の項目 {}
impl MValueObject for 箱の項目 {}

impl 箱の項目 {
    /// @explain 欄に並べる順の、6つの項目。長さを幅・奥行き・高さの順に並べ、続けて分割数を同じ順に並べる。
    pub const 全部: [Self; 6] = [
        Self::長さ(箱の寸法の項目::幅),
        Self::長さ(箱の寸法の項目::奥行き),
        Self::長さ(箱の寸法の項目::高さ),
        Self::分割数(箱の寸法の項目::幅),
        Self::分割数(箱の寸法の項目::奥行き),
        Self::分割数(箱の寸法の項目::高さ),
    ];

    /// @explain 項目の名前。利用者に見せる文に使う。長さの項目は軸の字を含まず、分割数の項目は寸法の軸の字(`座標軸::表記`)を頭に含む(「x の分割数」)。
    pub fn 名前(&self) -> Cow<'static, str> {
        match self {
            Self::長さ(寸法) => Cow::Borrowed(寸法.名前()),
            Self::分割数(寸法) => Cow::Owned(format!("{} の分割数", 寸法.軸().表記())),
        }
    }

    /// @explain 項目の名前に軸の字を添えるときの軸。長さの項目だけが持ち、分割数の項目は名前に軸の字を含むので無い。
    pub fn 軸(&self) -> Option<座標軸> {
        match self {
            Self::長さ(寸法) => Some(寸法.軸()),
            Self::分割数(_) => None,
        }
    }
}
