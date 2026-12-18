//! @proof この層が前に作った像だけを、映す前の識別子から探す表。
use crate::要素の識別子::識別子を鍵にするMap;
use crate::{位相つきのメッシュ, 元の要素, 要素の生成操作, 面の役, 面の識別子, 頂点の役, 頂点の識別子};
use blitz_design::MEntity;

/// @proof 由来と鏡の像の対応とは、同じ層の前回の出力にある鏡の像を、元の頂点または面の識別子から探す表である。
#[derive(Default)]
pub(super) struct 由来と鏡の像の対応<'前> {
    pub(super) 頂点map: 識別子を鍵にするMap<&'前 頂点の識別子, &'前 頂点の識別子>,
    pub(super) 面map: 識別子を鍵にするMap<&'前 面の識別子, &'前 面の識別子>,
}

impl<'前> 由来と鏡の像の対応<'前> {
    pub(super) fn from前の出力(前: &'前 位相つきのメッシュ, 操作: 要素の生成操作) -> Self {
        let 頂点map = 前
            .頂点list()
            .iter()
            .filter_map(|要素| {
                let 像 = 要素.識別子();
                let 由来 = 像.由来();
                match (由来.役(), 由来.元の要素list()) {
                    (頂点の役::鏡の像, [元の要素::頂点(元)]) if 由来.生成操作() == 操作 => Some((元, 像)),
                    _ => None,
                }
            })
            .collect();
        let 面map = 前
            .面list()
            .iter()
            .filter_map(|要素| {
                let 像 = 要素.識別子();
                let 由来 = 像.由来();
                match (由来.役(), 由来.元の要素list()) {
                    (面の役::鏡の像, [元の要素::面(元)]) if 由来.生成操作() == 操作 => Some((元, 像)),
                    _ => None,
                }
            })
            .collect();
        Self { 頂点map, 面map }
    }
}
