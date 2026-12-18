//! @explain 像の側の失われる値の要約: 層を動かす並べ替えで失われる像の側の値を、またぐ層ごとに並べた列。

use std::fmt;

use blitz_design::{MEntity, MValueObject, M不変Data};

use super::像の側の値が失われうる層kind::像の側の値が失われうる層Kind;
use super::層ごとの像の側の失われる値def::層ごとの像の側の失われる値;
use crate::操作の層;
use crate::鏡像::鏡像の下へ畳んだ値;

/// @explain 像の側の失われる値の要約とは、層を鏡像の層の下へ動かす並べ替えで、像の側に持つ値が元の側の値の鏡で置き換わって失われる層を、層ごとに(層の識別子・層の種類・失われる値の数)で並べた列のことである。並べ替えの後の層の並び順の下から順に並べる。失われる値が無い層は含まない。
/// 鏡像の層を上へ動かすと、鏡像の層をまたぐ層が複数になるので、要約は層ごとの項目を持つ。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct 像の側の失われる値の要約 {
    項目list: Vec<層ごとの像の側の失われる値>,
}

impl M不変Data for 像の側の失われる値の要約 {}
impl MValueObject for 像の側の失われる値の要約 {}

impl 像の側の失われる値の要約 {
    // @explain 並べ替えた範囲の層(並べ替えの後の下から順)と、層ごとの像の側の失われる値の数から作る。失われる値が零の層と、値を持たない層は含まない。
    pub(crate) fn from畳んだ層list(畳んだ層list: &[鏡像の下へ畳んだ値<操作の層>]) -> Self {
        let 項目list = 畳んだ層list
            .iter()
            .filter(|畳んだ層| !畳んだ層.捨てる数().零か())
            .filter_map(|畳んだ層| {
                let 層 = 畳んだ層.値();
                像の側の値が失われうる層Kind::from操作の層の中身(層.中身()).map(|種類| 層ごとの像の側の失われる値::from層と種類と数(*層.識別子(), 種類, 畳んだ層.捨てる数()))
            })
            .collect();
        Self { 項目list }
    }

    /// @explain 失われる値が無いか。無ければ、並べ替えは何も失わない。
    pub fn 空か(&self) -> bool {
        self.項目list.is_empty()
    }

    /// @contract 層ごとの項目。並べ替えの後の層の並び順の下から順である。
    pub fn 項目list(&self) -> &[層ごとの像の側の失われる値] {
        &self.項目list
    }
}

impl fmt::Display for 像の側の失われる値の要約 {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (添字, 項目) in self.項目list.iter().enumerate() {
            if 添字 > 0 {
                write!(書き先, "と")?;
            }
            write!(書き先, "{項目}")?;
        }
        Ok(())
    }
}
