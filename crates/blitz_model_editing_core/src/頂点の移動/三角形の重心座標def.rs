//! 3つの角の重みを持つ重心座標。位置と変位の補間が同じ重みを使うための値。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変位, 方向};

use super::三角形の辺kinddef::三角形の辺Kind;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 三角形の重心座標 {
    第1の重み: f32,
    第2の重み: f32,
    第3の重み: f32,
}

impl M不変Data for 三角形の重心座標 {}
impl MValueObject for 三角形の重心座標 {}

impl 三角形の重心座標 {
    // 面内の直交する2方向で計算し、細長い三角形で内積の差による桁落ちを避ける。
    pub(super) fn from面内への射影(底辺: 変位<ローカル>, 斜辺: 変位<ローカル>, 相対位置: 変位<ローカル>, 底辺の方向: 方向<ローカル>, 面内の垂直方向: 方向<ローカル>) -> Option<Self> {
        let 第3の重み = 相対位置.方向に沿う長さ(面内の垂直方向) / 斜辺.方向に沿う長さ(面内の垂直方向);
        let 第2の重み = (相対位置.方向に沿う長さ(底辺の方向) - 斜辺.方向に沿う長さ(底辺の方向) * 第3の重み) / 底辺.方向に沿う長さ(底辺の方向);
        let 第1の重み = 1.0 - 第2の重み - 第3の重み;
        [第1の重み, 第2の重み, 第3の重み].iter().all(|重み| 重み.is_finite() && *重み >= 0.0).then_some(Self { 第1の重み, 第2の重み, 第3の重み })
    }

    pub(super) fn from辺の比(辺: 三角形の辺Kind, 比: f32) -> Self {
        match 辺 {
            三角形の辺Kind::第1から第2 => Self {
                第1の重み: 1.0 - 比,
                第2の重み: 比,
                第3の重み: 0.0,
            },
            三角形の辺Kind::第2から第3 => Self {
                第1の重み: 0.0,
                第2の重み: 1.0 - 比,
                第3の重み: 比,
            },
            三角形の辺Kind::第3から第1 => Self {
                第1の重み: 比,
                第2の重み: 0.0,
                第3の重み: 1.0 - 比,
            },
        }
    }

    pub(super) fn 第1の重み(self) -> f32 {
        self.第1の重み
    }

    pub(super) fn 第2の重み(self) -> f32 {
        self.第2の重み
    }

    pub(super) fn 第3の重み(self) -> f32 {
        self.第3の重み
    }
}
