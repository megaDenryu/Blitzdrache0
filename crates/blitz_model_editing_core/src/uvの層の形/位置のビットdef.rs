//! @purpose @explain @see 位置のビット: 位置の3つの成分の単精度のビットの組。前の計算の結果を使い回すときに、今の入力の位置が前の入力の位置とビットまで同じかを比べる値。
//! `f32` の `==` は 0.0 と -0.0 を同じと見るので、位置の `==` で比べると、写し直した UV のビットが当て直したときと違いうる。使い回しの判断は、この値で比べる。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断6 の、写し直しの答えを使い回す節。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置};

use crate::メッシュの頂点List;

/// @explain 位置のビットとは、位置の3つの成分(x・y・z)の単精度の値のビットの組のことである。この値は、2つの位置の3成分のビット列がすべて同じときだけ等しくなる。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 位置のビット([u32; 3]);

impl M不変Data for 位置のビット {}
impl MValueObject for 位置のビット {}

impl 位置のビット {
    pub(crate) fn from位置(位置: 位置<ローカル>) -> Self {
        Self([位置.x(), 位置.y(), 位置.z()].map(|成分| 成分.値().to_bits()))
    }

    // @contract @explain 2つの頂点の列が同じ数の頂点を持ち、同じ添字の頂点の位置がビット単位で同じか。識別子は比べない(呼び出し側が要素の一致を先に確認する)。
    pub(crate) fn 二つの頂点listの位置がビットまで同じか(左の頂点list: &メッシュの頂点List, 右の頂点list: &メッシュの頂点List) -> bool {
        左の頂点list.len() == 右の頂点list.len() && 左の頂点list.iter().zip(右の頂点list).all(|(左, 右)| Self::from位置(左.位置()) == Self::from位置(右.位置()))
    }
}
