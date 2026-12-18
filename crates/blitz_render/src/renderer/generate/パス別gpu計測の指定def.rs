//! @purpose @explain シーンの側に依らない資源の生成へ、パス別GPU計測を作るかと、作るときの合成区間の宣言を渡す指定。
//! シーンの側に依らない資源の生成は、合成区間の中身(どのパスの和をどの名前で出すか)を知らない。宣言はパス名を所有する層から集め、シーンも描く側の生成処理が渡す。
//! 作らないことを`Option`の`None`でなくこの選択肢で表すのは、`None`が「合成区間が1つも無い計測を作る」とも読めるためである。

use blitz_design::M不変Data;

use super::コア資源::コア資源;
use crate::error::レンダラーError;
use crate::vulkan::パス別gpu計測::{パス別GPU計測, 合成区間の宣言};

#[derive(Clone)]
pub(super) enum パス別GPU計測の指定 {
    作らない,                  // UIだけを描くレンダラー。パスごとのGPU時間を測るシーンのパスを積まない
    作る(Vec<合成区間の宣言>), // シーンも描くレンダラー。合成区間の宣言を入れたVecを計測へ渡す
}

impl M不変Data for パス別GPU計測の指定 {}

impl パス別GPU計測の指定 {
    /// @external @explain 作ると指定したときだけ、コア資源の装置で計測を作る。タイムスタンプに対応しない装置では、作ると指定しても`None`を返す(判断30)。
    pub(super) fn try_intoパス別gpu計測(self, コア: &コア資源) -> Result<Option<パス別GPU計測>, レンダラーError> {
        match self {
            Self::作らない => Ok(None),
            Self::作る(合成区間list) => パス別GPU計測::try_new(コア.装置.device(), コア.タイムスタンプ対応か, コア.タイムスタンプ周期ns, 合成区間list),
        }
    }
}
