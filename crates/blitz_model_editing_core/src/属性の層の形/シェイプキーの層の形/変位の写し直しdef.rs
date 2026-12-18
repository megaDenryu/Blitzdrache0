//! @explain 控えた形と入力が同じ形かどうかで決まる変位の写し方。
use super::シェイプキーの強さ;
use super::入力へ写した変位list::入力へ写した変位List;
use super::強さを掛けた変位の和def::強さを掛けた変位の和;
use crate::位相つきのメッシュ;
use crate::位置による写し直し::変位の対応List;
use crate::属性の層の形::控えた形;
use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変位};

#[derive(Debug, Clone, PartialEq)]
pub(super) enum 変位の写し直し {
    同じ形,
    写し直す(変位の対応List),
}

impl M不変Data for 変位の写し直し {}
impl MValueObject for 変位の写し直し {}

impl 変位の写し直し {
    pub(super) fn from形と入力(形: &控えた形, 入力: &位相つきのメッシュ) -> Self {
        if 形.メッシュと同じ形か(入力) {
            Self::同じ形
        } else {
            Self::写し直す(変位の対応List::from形と入力(形, 入力))
        }
    }

    // @explain @contract 控えた形の頂点順の変位を入力の全頂点順へ写し、強さを掛けて、変位の和へ足す。同じ形なら写さずにそのまま足す。前提: 変位の和の要素数は、入力の頂点数に等しい。
    pub(super) fn 強さを掛けた変位を足す(&self, 変位の和: &mut 強さを掛けた変位の和, 強さ: シェイプキーの強さ, 元の変位list: &[変位<ローカル>]) {
        match self {
            Self::同じ形 => 変位の和.強さを掛けた変位listを足す(強さ, 元の変位list.iter().copied()),
            Self::写し直す(対応) => 変位の和.強さを掛けた変位listを足す(強さ, 対応.iter写し直した変位(元の変位list)),
        }
    }

    // @explain 控えた形の頂点順の変位を、入力の全頂点順へ写した列。同じ形ならそのまま複製する。
    pub(super) fn to入力へ写した変位list(&self, 元の変位list: &[変位<ローカル>]) -> 入力へ写した変位List {
        入力へ写した変位List::from変位list(match self {
            Self::同じ形 => 元の変位list.to_vec(),
            Self::写し直す(対応) => 対応.iter写し直した変位(元の変位list).collect(),
        })
    }
}
