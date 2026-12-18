//! @explain 平面の項目: 元の形の層の欄に並べる、平面の寸法の項目1つ。

use std::borrow::Cow;

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;

/// @explain 平面の項目とは、元の形の層の欄に並べる、平面の寸法の項目1つのことである。幅は x、奥行きは z の向きである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 平面の項目 {
    /// @explain 幅(x の向きの長さ)。
    幅,
    /// @explain 奥行き(z の向きの長さ)。
    奥行き,
    幅の分割数,
    奥行きの分割数,
}

impl M不変Data for 平面の項目 {}
impl MValueObject for 平面の項目 {}

impl 平面の項目 {
    /// @explain 欄に並べる順の、4つの項目。
    pub const 全部: [Self; 4] = [Self::幅, Self::奥行き, Self::幅の分割数, Self::奥行きの分割数];

    /// @explain 項目の名前。利用者に見せる文に使う。長さの項目は軸の字を含まず、分割数の項目は軸の字(`座標軸::表記`)を頭に含む(「x の分割数」)。
    pub fn 名前(&self) -> Cow<'static, str> {
        match self {
            Self::幅 => Cow::Borrowed("幅"),
            Self::奥行き => Cow::Borrowed("奥行き"),
            Self::幅の分割数 => Cow::Owned(format!("{} の分割数", 座標軸::X.表記())),
            Self::奥行きの分割数 => Cow::Owned(format!("{} の分割数", 座標軸::Z.表記())),
        }
    }

    /// @explain 項目の名前に軸の字を添えるときの軸。長さの項目だけが持ち、分割数の項目は名前に軸の字を含むので無い。
    pub fn 軸(&self) -> Option<座標軸> {
        match self {
            Self::幅 => Some(座標軸::X),
            Self::奥行き => Some(座標軸::Z),
            Self::幅の分割数 | Self::奥行きの分割数 => None,
        }
    }
}
