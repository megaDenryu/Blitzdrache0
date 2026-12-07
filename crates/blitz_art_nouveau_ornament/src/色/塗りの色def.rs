//! 塗りの色。

use blitz_design::{MValueObject, M不変Data};

use super::{放射グラデーション, 線形グラデーション, 色};

/// 塗りの色とは、塗るときと線を引くときに使う色かグラデーションのことである。Canvas の `fillStyle` と `strokeStyle` に入れる値に当たる。
#[derive(Debug, Clone, PartialEq)]
pub enum 塗りの色 {
    /// 1つの色で塗る。
    単色(色),
    /// 線形グラデーションで塗る。
    線形グラデーション(線形グラデーション),
    /// 放射グラデーションで塗る。
    放射グラデーション(放射グラデーション),
}

impl M不変Data for 塗りの色 {}
impl MValueObject for 塗りの色 {}

impl Default for 塗りの色 {
    /// Canvas の `fillStyle` と `strokeStyle` の既定と同じ、不透明な黒。
    fn default() -> Self {
        Self::単色(色::from16進(0x000000))
    }
}

impl From<色> for 塗りの色 {
    /// 1つの色で塗る塗りの色にする。
    fn from(色: 色) -> Self {
        Self::単色(色)
    }
}

impl From<線形グラデーション> for 塗りの色 {
    /// 線形グラデーションで塗る塗りの色にする。
    fn from(グラデーション: 線形グラデーション) -> Self {
        Self::線形グラデーション(グラデーション)
    }
}

impl From<放射グラデーション> for 塗りの色 {
    /// 放射グラデーションで塗る塗りの色にする。
    fn from(グラデーション: 放射グラデーション) -> Self {
        Self::放射グラデーション(グラデーション)
    }
}
