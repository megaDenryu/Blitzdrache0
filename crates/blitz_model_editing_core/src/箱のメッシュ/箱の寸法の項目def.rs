//! @explain 箱の寸法の項目: 箱の寸法の、軸ごとの項目。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;

/// @explain 箱の寸法の項目とは、箱の寸法が軸ごとに持つ項目のことである。幅は x、高さは y、奥行きは z の向きである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum 箱の寸法の項目 {
    /// @explain 幅(x の向き)。
    幅,
    /// @explain 奥行き(z の向き)。
    奥行き,
    /// @explain 高さ(y の向き)。
    高さ,
}

impl M不変Data for 箱の寸法の項目 {}
impl MValueObject for 箱の寸法の項目 {}

impl 箱の寸法の項目 {
    /// @explain 項目の名前。軸の字を含まない。画面の見出しでは、`軸` の字を添えて組む。
    pub fn 名前(&self) -> &'static str {
        match self {
            Self::幅 => "幅",
            Self::奥行き => "奥行き",
            Self::高さ => "高さ",
        }
    }

    pub fn 軸(&self) -> 座標軸 {
        match self {
            Self::幅 => 座標軸::X,
            Self::奥行き => 座標軸::Z,
            Self::高さ => 座標軸::Y,
        }
    }
}
