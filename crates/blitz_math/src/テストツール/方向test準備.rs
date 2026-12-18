//! @purpose 方向の回帰テストの準備。担当するのは、単位長の成分から部品ローカルの方向を作ることである。

#![allow(clippy::unwrap_used)]

use crate::{方向, 部品ローカル};

impl 方向<部品ローカル> {
    pub(crate) fn from単位長の成分(x: f32, y: f32, z: f32) -> Self {
        Self::try_new(x, y, z).unwrap()
    }
}
