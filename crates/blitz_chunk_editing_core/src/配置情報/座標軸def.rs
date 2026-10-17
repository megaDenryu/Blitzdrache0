//! 座標軸: 配置情報の位置・回転・大きさの欄とギズモが名指す、x・y・z の軸のどれか。
//! ワールドでは x が東、y が上、z が南の正の向きである(エディターのシーンビューとゲームのワールドと同じ。`blitz_engine` の `チャンク座標::calc大域原点` が東西の番号を x、南北の番号を z へ置く)。

use blitz_design::{MValueObject, M不変Data};

/// 座標軸とは、x・y・z の軸のどれかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum 座標軸 {
    /// x の軸。ワールドでは東の向き。
    X,
    /// y の軸。ワールドでは上の向き。
    Y,
    /// z の軸。ワールドでは南の向き。
    Z,
}

impl M不変Data for 座標軸 {}
impl MValueObject for 座標軸 {}

impl 座標軸 {
    /// 3つの軸を x・y・z の順に並べたもの。
    pub const 全部: [Self; 3] = [Self::X, Self::Y, Self::Z];

    /// 欄の見出しに添える軸の表記。
    pub fn 表記(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
        }
    }
}
