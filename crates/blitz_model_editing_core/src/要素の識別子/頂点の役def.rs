//! 頂点の役: 頂点が、作った操作の中でどういう役で作られたか。

use blitz_design::{MValueObject, M不変Data};

use crate::箱の頂点の位置;

/// 頂点の役とは、頂点を作った操作の中で、その頂点が果たす役のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 頂点の役 {
    /// 箱の頂点。箱の中の位置を、各軸の既約分数の比で持つ。元の要素は無い。
    箱の頂点(箱の頂点の位置),
    /// 鏡の像。鏡に映す層が、元の頂点を鏡の面で写して作った頂点である。元の要素は写した元の頂点1つである。
    鏡の像,
}

impl M不変Data for 頂点の役 {}
impl MValueObject for 頂点の役 {}
