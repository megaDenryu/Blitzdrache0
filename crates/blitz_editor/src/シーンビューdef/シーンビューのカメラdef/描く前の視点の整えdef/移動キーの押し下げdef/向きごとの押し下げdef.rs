//! @explain 向きごとの押し下げ: 1つの場所(文字キーか矢印キー)の移動キーについて、前・後ろ・右・左・上・下の向きのキーをそれぞれ押しているかを持つ値。
//! 移動キーの押し下げが場所ごとに1つずつ持ち、2つを合わせて移動の向きを決める。

use blitz_design::{MValueObject, M不変Data};

use super::{キーで求めた移動の向き, 移動キー, 軸の向き};

/// @explain 向きごとの押し下げとは、前・後ろ・右・左・上・下の向きの移動キーをそれぞれ押しているかの組のことである。キーの出来事のたびに、1つの向きを替えた新しい値を作って置き換える。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct 向きごとの押し下げ {
    前へ: bool,
    後ろへ: bool,
    右へ: bool,
    左へ: bool,
    上へ: bool,
    下へ: bool,
}

impl M不変Data for 向きごとの押し下げ {}
impl MValueObject for 向きごとの押し下げ {}

impl 向きごとの押し下げ {
    pub(crate) fn empty() -> Self {
        Self::default()
    }

    pub(crate) fn with押しているか(self, キー: 移動キー, 押しているか: bool) -> Self {
        match キー {
            移動キー::前へ => Self { 前へ: 押しているか, ..self },
            移動キー::後ろへ => Self { 後ろへ: 押しているか, ..self },
            移動キー::右へ => Self { 右へ: 押しているか, ..self },
            移動キー::左へ => Self { 左へ: 押しているか, ..self },
            移動キー::上へ => Self { 上へ: 押しているか, ..self },
            移動キー::下へ => Self { 下へ: 押しているか, ..self },
        }
    }

    pub(crate) fn 押しているか(&self) -> bool {
        self.前へ || self.後ろへ || self.右へ || self.左へ || self.上へ || self.下へ
    }

    /// @explain 相手の場所の押し下げと合わせて、どちらかの場所で押している向きを押しているとみなした移動の向き。
    pub(crate) fn もう一方の押し下げと合わせた移動の向き(&self, 相手: &Self) -> キーで求めた移動の向き {
        キーで求めた移動の向き::from軸の向き(
            軸の向き::from対のキー(self.前へ || 相手.前へ, self.後ろへ || 相手.後ろへ),
            軸の向き::from対のキー(self.右へ || 相手.右へ, self.左へ || 相手.左へ),
            軸の向き::from対のキー(self.上へ || 相手.上へ, self.下へ || 相手.下へ),
        )
    }
}
