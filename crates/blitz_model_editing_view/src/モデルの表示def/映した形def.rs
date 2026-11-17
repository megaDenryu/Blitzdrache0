//! 映した形: 映したモデルの、世界の境界箱。計算したメッシュから揃えるときに求め、揃え直すまで持つ。
//! 境界箱は、全頂点を `toモデルのワールド位置` で写した位置を囲み、面と同じ配置を通す。辺の線は持たず、置くときに求めて残る線の集まりへ渡す(`モデルの辺の線の集まり`)。

use blitz_design::{MValueObject, M不変Data};
use blitz_engine::世界の境界箱;
use blitz_model_editing_core::位相つきのメッシュ;

use crate::モデルの配置::toモデルのワールド位置;

/// 映した形とは、映したモデルの全頂点を囲む世界の境界箱のことである。何も映していないとき、頂点が無いときは、箱が無い。揃えるたびに丸ごと置き換え、書き換えない。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 映した形 {
    境界箱: Option<世界の境界箱>,
}

impl M不変Data for 映した形 {}
impl MValueObject for 映した形 {}

impl 映した形 {
    /// 何も映していない形。
    pub(super) fn empty() -> Self {
        Self { 境界箱: None }
    }

    /// 計算したメッシュの全頂点の境界箱を求める。
    pub(super) fn from計算したメッシュ(メッシュ: &位相つきのメッシュ) -> Self {
        Self {
            境界箱: 世界の境界箱::from角の並び(メッシュ.頂点list().iter().map(|頂点| toモデルのワールド位置(頂点.位置()))),
        }
    }

    /// 全頂点を囲む世界の境界箱。頂点が無ければ無い。
    pub(super) fn 境界箱(&self) -> Option<世界の境界箱> {
        self.境界箱
    }
}
