//! @explain @purpose 骨の重みの組List: 頂点1つの骨の重みの組の列。組が上限の数までなら確保せずに持ち、超えたら共有して持つので、複製するときに確保しない。

use std::sync::Arc;

use blitz_design::{MValueObject, M不変Data};

use super::{スキンの重み, 共有される骨の重みの組List, 骨の重みの組};
use crate::確保を抑えたlist::{溢れたList, 確保を抑えたList};
use crate::{ゲームの形の頂点ウェイト, 骨の識別子};

// @explain 確保せずに持つ組の数の上限。ゲームの形の変形に使う骨の数の上限から取る。変形に使う骨の数を超えて塗った頂点は少ないので、ブラシで塗った頂点のほとんどはこの中に収まる。
const 確保せずに持つ組の数: usize = ゲームの形の頂点ウェイト::骨の数の上限;

/// @explain @purpose 骨の重みの組Listとは、頂点1つの骨の重みの組を、作った側が決めた順に並べた列のことである。
/// 組が上限の数までなら配列に持ち、超えたら `Arc` で共有して持つ(`確保を抑えたList`)。属性を流すたびに頂点の数だけ確保と解放をしないためである。複製は確保しない。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 骨の重みの組List(確保を抑えたList<Arc<共有される骨の重みの組List>, 確保せずに持つ組の数>);

impl M不変Data for 骨の重みの組List {}
impl MValueObject for 骨の重みの組List {}

// @explain 組が上限の数より多い頂点は、組の列を共有して持つ。
impl 溢れたList for Arc<共有される骨の重みの組List> {
    type 要素 = 骨の重みの組;

    fn 空きを埋める要素() -> 骨の重みの組 {
        骨の重みの組::from骨と重み(骨の識別子::from番号(0), スキンの重み::zero())
    }

    fn from要素list(要素list: Vec<骨の重みの組>) -> Self {
        Arc::new(共有される骨の重みの組List::from組list(要素list))
    }

    fn 要素list(&self) -> &[骨の重みの組] {
        self.組list()
    }
}

impl FromIterator<骨の重みの組> for 骨の重みの組List {
    // @explain 組を順に受け取る。
    fn from_iter<I: IntoIterator<Item = 骨の重みの組>>(組iter: I) -> Self {
        Self(組iter.into_iter().collect())
    }
}

impl 骨の重みの組List {
    // @explain 骨の重みの組の列。
    pub(super) fn 組list(&self) -> &[骨の重みの組] {
        self.0.要素list()
    }
}
