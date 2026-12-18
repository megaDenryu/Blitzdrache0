//! @explain 入力の頂点に対応する控えの頂点と、変位を混ぜる重み。
use super::三角形の重心座標def::三角形の重心座標;
use super::面の上で混ぜる値;
use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変位};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct 控えの頂点の添字(usize);

impl M不変Data for 控えの頂点の添字 {}
impl MValueObject for 控えの頂点の添字 {}

impl 控えの頂点の添字 {
    pub(super) fn from添字(添字: usize) -> Self {
        Self(添字)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub(super) enum 変位の対応 {
    範囲外,
    同じ頂点(控えの頂点の添字),
    面の上([(控えの頂点の添字, f32); 3]),
}

impl M不変Data for 変位の対応 {}
impl MValueObject for 変位の対応 {}

impl From<控えの頂点の添字> for 変位の対応 {
    fn from(添字: 控えの頂点の添字) -> Self {
        Self::同じ頂点(添字)
    }
}

impl 面の上で混ぜる値 for 控えの頂点の添字 {
    type 写し直した値 = 変位の対応;

    fn calc重心座標で混ぜた値([第1, 第2, 第3]: [&Self; 3], 座標: 三角形の重心座標) -> 変位の対応 {
        変位の対応::面の上([(*第1, 座標.第1の重み()), (*第2, 座標.第2の重み()), (*第3, 座標.第3の重み())])
    }
}

impl 変位の対応 {
    pub(super) fn iter使った控えの頂点の添字(&self) -> impl Iterator<Item = usize> {
        let 添字list = match self {
            Self::範囲外 => [None; 3],
            Self::同じ頂点(添字) => [Some(添字.0), None, None],
            Self::面の上(角list) => 角list.map(|(添字, 重み)| (重み > 0.0).then_some(添字.0)),
        };
        添字list.into_iter().flatten()
    }

    pub(super) fn calc変位(&self, 元の変位list: &[変位<ローカル>]) -> 変位<ローカル> {
        match self {
            Self::範囲外 => 変位::零(),
            Self::同じ頂点(添字) => 元の変位list[添字.0],
            Self::面の上(角list) => 角list.iter().fold(変位::零(), |和, &(添字, 重み)| 和 + 元の変位list[添字.0].比で伸ばす(重み)),
        }
    }
}
