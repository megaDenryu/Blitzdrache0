//! 入力の頂点に対応する控えの頂点と、変位を混ぜる重み。
use super::三角形の重心座標def::三角形の重心座標;
use super::{値を写し直す控え, 控えた値の頂点, 範囲の外の扱い, 面の上で混ぜる値};
use crate::位相つきのメッシュ;
use crate::属性の層の形::控えた形;
use blitz_design::{MEntity, MValueObject, M不変Data};
use blitz_math::{ローカル, 変位};

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum 変位の当て先 {
    範囲外,
    同じ頂点(usize),
    面の上([(usize, f32); 3]),
}
impl M不変Data for 変位の当て先 {}
impl MValueObject for 変位の当て先 {}
impl 面の上で混ぜる値 for 変位の当て先 {
    fn calc重心座標で混ぜた値(角list: [&Self; 3], 座標: 三角形の重心座標) -> Self {
        let 添字list = 角list.map(|角| match 角 {
            Self::同じ頂点(添字) => *添字,
            _ => unreachable!("索引の角は控えの頂点を指す"),
        });
        Self::面の上([(添字list[0], 座標.第1の重み()), (添字list[1], 座標.第2の重み()), (添字list[2], 座標.第3の重み())])
    }
}
impl 変位の当て先 {
    pub(crate) fn calc対応list(形: &控えた形, 入力: &位相つきのメッシュ) -> Vec<Self> {
        let 値list: Vec<_> = (0..形.頂点list().len()).map(Self::同じ頂点).collect();
        let 頂点list = 形.頂点list().iter().zip(&値list).map(|(頂点, 値)| 控えた値の頂点::from識別子と位置と値(頂点.識別子(), 頂点.位置(), 値)).collect();
        値を写し直す控え::from頂点と面(頂点list, 形.面list()).calc今のメッシュへ写し直した値list(入力, &範囲の外の扱い::控えの範囲から遠ければ既定の値 { 既定の値: Self::範囲外 })
    }

    pub(crate) fn apply対応済み(&self, 対応済み: &mut [bool]) {
        match self {
            Self::範囲外 => {}
            Self::同じ頂点(添字) => 対応済み[*添字] = true,
            Self::面の上(角list) => {
                for &(添字, 重み) in 角list {
                    対応済み[添字] |= 重み > 0.0;
                }
            }
        }
    }

    pub(crate) fn calc変位(&self, 元: &[変位<ローカル>]) -> 変位<ローカル> {
        match self {
            Self::範囲外 => 変位::零(),
            Self::同じ頂点(添字) => 元[*添字],
            Self::面の上(角list) => 角list.iter().fold(変位::零(), |和, &(添字, 重み)| 和 + 元[添字].比で伸ばす(重み)),
        }
    }
}
