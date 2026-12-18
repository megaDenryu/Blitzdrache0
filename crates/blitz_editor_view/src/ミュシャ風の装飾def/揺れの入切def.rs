//! @explain 揺れの入切。植物を風で揺らすかを、利用者が選んだ状態として持つ。

use blitz_art_nouveau_ornament::植物::{場面の揺れ, 経過秒};
use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 揺れの入切とは、植物を風で揺らすか止めるかの、利用者が選んだ状態のことである。既定は切であり、保存しない。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum 揺れの入切 {
    /// @explain 風で揺らす。
    入,
    /// @explain 揺らさない。
    #[default]
    切,
}

impl M不変Data for 揺れの入切 {}
impl MValueObject for 揺れの入切 {}

impl 揺れの入切 {
    pub(super) const fn 切り替える(self) -> Self {
        match self {
            Self::入 => Self::切,
            Self::切 => Self::入,
        }
    }

    pub(super) const fn 揺らすか(self) -> bool {
        matches!(self, Self::入)
    }

    /// @explain 装飾クレート(`blitz_art_nouveau_ornament`)の植物へ渡す揺れ。入のときだけ、渡された経過秒の位相で揺らす。
    pub(super) const fn to場面の揺れ(self, 揺れの位相: 経過秒) -> 場面の揺れ {
        match self {
            Self::入 => 場面の揺れ::経過秒で揺らす(揺れの位相),
            Self::切 => 場面の揺れ::揺らさない,
        }
    }
}
