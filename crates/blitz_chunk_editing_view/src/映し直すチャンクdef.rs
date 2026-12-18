//! @purpose @explain @see 映し直すチャンク: 次の描画の前に地面を焼き直して映し直すチャンクの座標の集まり。ブラシは押し当てるたびに、その押し当てが書き換えうるチャンク(変更の範囲の触ったチャンク座標)を足していく。
//!
//! 押しているあいだに焼き直すのは、押し当てが書き換えたチャンクだけである。1チャンクの格子点が129×129になり、映している全部のチャンク(最大9つ)を焼き直すと、描画1回の計算コストが映しているチャンクの数の倍になるためである。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「複数のチャンクの約束」の規則7。

use blitz_chunk_editing_core::{チャンク座標, チャンク編集の変更の範囲};
use blitz_design::{MValueObject, M不変Data};

/// @explain 映し直すチャンクとは、次の描画の前に焼き直して映し直すチャンクの座標の、重なりの無い並びのことである。
#[derive(Debug, Clone, PartialEq, Default)]
pub struct 映し直すチャンク {
    座標list: Vec<チャンク座標>,
}

impl M不変Data for 映し直すチャンク {}
impl MValueObject for 映し直すチャンク {}

impl 映し直すチャンク {
    pub fn 無し() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn 変更の範囲を足した値(self, 範囲: &チャンク編集の変更の範囲) -> Self {
        範囲.触ったチャンク座標().iter().fold(self, |集まり, 座標| 集まり.座標を足した値(*座標))
    }

    /// @contract チャンク座標を1つ足した集まりを返す。すでに含んでいれば同じ集まりである。
    #[must_use]
    pub fn 座標を足した値(mut self, 座標: チャンク座標) -> Self {
        if !self.座標を含むか(座標) {
            self.座標list.push(座標);
        }
        self
    }

    pub fn 座標を含むか(&self, 座標: チャンク座標) -> bool {
        self.座標list.contains(&座標)
    }
}
