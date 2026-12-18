//! @explain 円柱の項目: 元の形の層の欄に並べる、円柱の寸法の項目1つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;

/// @proof 円柱の項目とは、元の形の層の欄に並べる、円柱の寸法の項目1つのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 円柱の項目 {
    半径,
    /// @explain 高さ(y の向きの長さ)。
    高さ,
    周の分割数,
    高さの分割数,
}

impl M不変Data for 円柱の項目 {}
impl MValueObject for 円柱の項目 {}

impl 円柱の項目 {
    /// @explain 欄に並べる順の、4つの項目。
    pub const 全部: [Self; 4] = [Self::半径, Self::高さ, Self::周の分割数, Self::高さの分割数];

    /// @explain 項目の名前。利用者に見せる文に使う。
    pub fn 名前(&self) -> &'static str {
        match self {
            Self::半径 => "半径",
            Self::高さ => "高さ",
            Self::周の分割数 => "周の分割数",
            Self::高さの分割数 => "高さの分割数",
        }
    }

    /// @contract @explain 項目の名前に軸の字を添えるときの軸。向きを持つ長さの項目(高さ)だけが持つ。
    pub fn 軸(&self) -> Option<座標軸> {
        match self {
            Self::高さ => Some(座標軸::Y),
            Self::半径 | Self::周の分割数 | Self::高さの分割数 => None,
        }
    }
}
