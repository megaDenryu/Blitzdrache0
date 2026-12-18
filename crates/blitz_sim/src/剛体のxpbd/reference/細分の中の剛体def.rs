//! @explain 細分の中の剛体: 参照計算が細分1本の間だけ持つ剛体の作業域。動かせない剛体は配置だけを、動的剛体は前の状態と予測の状態と質量特性を持つ。
//! 拘束の反復はここから参加者を作り、補正を予測の状態へ適用する(判断8の「補正は予測の型だけに掛かる」)。

use blitz_design::{MModelState, M不変Data};

use super::super::correction::姿勢自由度の補正;
use super::super::participant::姿勢自由度の参加者;
use super::super::予測の状態def::予測の状態;
use super::super::前の状態def::前の状態;
use crate::ontology::{M時間局所状態, 物理小刻み};
use crate::剛体の状態と作用::{質量特性, 配置};

#[derive(Clone)]
pub(super) enum 細分の中の剛体 {
    動かせない { 配置: 配置 },
    動的 { 前の状態: 前の状態, 予測: 予測の状態, 質量特性: 質量特性 },
}

impl M不変Data for 細分の中の剛体 {}
impl MModelState for 細分の中の剛体 {}

impl M時間局所状態 for 細分の中の剛体 {
    type 生存範囲 = 物理小刻み;
}

impl 細分の中の剛体 {
    // @explain 拘束の射影が読む参加者。動的剛体はワールドの逆慣性を現在の予測の姿勢で組む。
    pub(super) fn 参加者(&self) -> 姿勢自由度の参加者 {
        match self {
            Self::動かせない { 配置 } => 姿勢自由度の参加者::動かせない(*配置),
            Self::動的 { 予測, 質量特性, .. } => 姿勢自由度の参加者::動的(*予測.配置(), 質量特性),
        }
    }

    // @contract @purpose 補正を予測の状態へ足した剛体。動かせない剛体は変えない(補正は零のはずであり、零でなくても受け付けない)。
    // `M不変Data` の法則により自分を書き換えず新しい値を返す(2026-09-20 のオーナー裁定。拘束反復の内側の複製の計算コストは測っていない)。
    pub(super) fn 補正を適用した剛体(&self, 補正: &姿勢自由度の補正) -> Self {
        match self {
            Self::動かせない { .. } => self.clone(),
            Self::動的 { 前の状態, 予測, 質量特性 } => Self::動的 {
                前の状態: *前の状態,
                予測: 予測.apply補正(補正),
                質量特性: *質量特性,
            },
        }
    }
}
