//! 平面の項目: 元の形の層の欄に並べる、平面の寸法の項目1つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;

/// 平面の項目とは、元の形の層の欄に並べる、平面の寸法の項目1つのことである。幅は x、奥行きは z の向きである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 平面の項目 {
    /// 幅(x の向きの長さ)。
    幅,
    /// 奥行き(z の向きの長さ)。
    奥行き,
    /// 幅の分割数。
    幅の分割数,
    /// 奥行きの分割数。
    奥行きの分割数,
}

impl M不変Data for 平面の項目 {}
impl MValueObject for 平面の項目 {}

impl 平面の項目 {
    /// 欄に並べる順の、4つの項目。
    pub const 全部: [Self; 4] = [Self::幅, Self::奥行き, Self::幅の分割数, Self::奥行きの分割数];

    /// 項目の名前。利用者に見せる文に使う。長さの項目は軸の字を含まない。
    pub fn 名前(&self) -> &'static str {
        match self {
            Self::幅 => "幅",
            Self::奥行き => "奥行き",
            Self::幅の分割数 => "X の分割数",
            Self::奥行きの分割数 => "Z の分割数",
        }
    }

    /// 項目の名前に軸の字を添えるときの軸。長さの項目だけが持ち、分割数の項目は名前に軸の字を含むので無い。
    pub fn 軸(&self) -> Option<座標軸> {
        match self {
            Self::幅 => Some(座標軸::X),
            Self::奥行き => Some(座標軸::Z),
            Self::幅の分割数 | Self::奥行きの分割数 => None,
        }
    }
}
