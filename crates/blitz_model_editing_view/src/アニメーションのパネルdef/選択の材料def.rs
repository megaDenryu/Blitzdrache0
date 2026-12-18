//! @explain 選択の材料: 木を組むために選んだキーフレームの選択から取り出した、選んだキーフレームと仮に動かしている時間差の組。
//! 仮に動かしている時間差は、選んだキーフレームを格子の刻みへ丸めた時間差だけ動かして描くために使い、ドラッグしていなければ None になる。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{アニメーションクリップ, アニメーションクリップの中の時刻, キーフレームの指定};

use super::キーフレームの選択def::キーフレームの選択;
use crate::アニメーションクリップの格子def::アニメーションクリップの格子;

/// @explain 選択の材料とは、選んだキーフレームと、選んだキーフレームを仮に動かしている時間差(動かしていなければ None)の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 選択の材料 {
    キーフレームset: BTreeSet<キーフレームの指定>,
    ドラッグの時間差: Option<アニメーションクリップの中の時刻>,
}

impl M不変Data for 選択の材料 {}
impl MValueObject for 選択の材料 {}

impl 選択の材料 {
    /// @explain @contract パネルの選択(選んでいなければ None)と、選んでいるものとして扱うアニメーションクリップ(無いこともある)から作る。仮の時間差は、選択がドラッグ中で、動かしたとみなす距離を超えていて、アニメーションクリップがあるときだけ持つ。
    pub(super) fn from選択とアニメーションクリップ(選択: Option<&キーフレームの選択>, アニメーションクリップ: Option<&アニメーションクリップ>) -> Self {
        let 刻み = アニメーションクリップ.map(|クリップ| アニメーションクリップの格子::fromアニメーションクリップ(クリップ).刻み());
        Self {
            キーフレームset: 選択.map_or_else(BTreeSet::new, |選択| 選択.キーフレームset().clone()),
            ドラッグの時間差: 選択.and_then(|選択| 選択.ドラッグ()?.find丸めた時間差(刻み?)),
        }
    }

    pub(super) fn キーフレームset(&self) -> &BTreeSet<キーフレームの指定> {
        &self.キーフレームset
    }

    /// @explain 選んだキーフレームを仮に動かしている時間差。動かしていなければ None。
    pub(super) fn ドラッグの時間差(&self) -> Option<アニメーションクリップの中の時刻> {
        self.ドラッグの時間差
    }

    pub(super) fn 選んでいるか(&self) -> bool {
        !self.キーフレームset.is_empty()
    }
}
