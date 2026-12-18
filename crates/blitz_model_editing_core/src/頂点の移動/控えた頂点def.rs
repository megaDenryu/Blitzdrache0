//! @explain 控えた頂点: 頂点の移動の控えが持つ、頂点1つの識別子と、動かす前の位置と、変位。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置, 変位};

use crate::頂点の識別子;

/// @explain @contract 控えた頂点とは、頂点の移動の控えが持つ頂点1つについて、識別子と、動かす前の位置と、動かした変位の組のことである。
/// 動かした頂点は変位が0でないとは限らない。動かさなかった周りの頂点は、変位が0である。
#[derive(Debug, Clone, PartialEq)]
pub struct 控えた頂点 {
    識別子: 頂点の識別子,
    動かす前の位置: 位置<ローカル>,
    変位: 変位<ローカル>,
}

impl M不変Data for 控えた頂点 {}
impl MValueObject for 控えた頂点 {}

impl 控えた頂点 {
    /// @explain 識別子と、動かす前の位置と、変位から、控えた頂点を作る。動かさなかった頂点の変位は零にする。
    pub(crate) fn from識別子と動かす前の位置と変位(識別子: 頂点の識別子, 動かす前の位置: 位置<ローカル>, 変位: 変位<ローカル>) -> Self {
        Self { 識別子, 動かす前の位置, 変位 }
    }

    pub fn 識別子(&self) -> &頂点の識別子 {
        &self.識別子
    }

    pub fn 動かす前の位置(&self) -> 位置<ローカル> {
        self.動かす前の位置
    }

    /// @explain 動かした変位。動かさなかった頂点は零である。
    pub fn 変位(&self) -> 変位<ローカル> {
        self.変位
    }
}
