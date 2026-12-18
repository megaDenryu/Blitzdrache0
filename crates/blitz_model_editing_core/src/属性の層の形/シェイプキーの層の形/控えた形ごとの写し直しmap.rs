//! @explain @purpose @coupled 控えた形ごとの写し直しMap: 1つの層の入力へシェイプキーの変位を写すとき、同じ控えた形(同じ `Arc`)を共有するシェイプキーの写し直しを、控えた形ごとに1回だけ計算して共有する表。
//! 層の合成(`シェイプキーの層::apply`)と、ドラッグ中の事前計算(`to頂点を動かす事前計算`)が、同じ表で写し直しを共有する。同じ控えた形の写し直しを、シェイプキーの数だけ計算し直さないためである。
//! 入力を借りるため、設計解釈マーカーを付けない。

use std::collections::HashMap;
use std::sync::Arc;

use super::変位の写し直しdef::変位の写し直し;
use super::編集時の控え;
use crate::位相つきのメッシュ;
use crate::属性の層の形::控えた形;

pub(super) struct 控えた形ごとの写し直しMap<'入力> {
    入力: &'入力 位相つきのメッシュ,
    写し直しmap: HashMap<*const 控えた形, 変位の写し直し>, // 控えた形の Arc のポインタをキーにして探す
}

impl<'入力> 控えた形ごとの写し直しMap<'入力> {
    pub(super) fn from入力(入力: &'入力 位相つきのメッシュ) -> Self {
        Self { 入力, 写し直しmap: HashMap::new() }
    }

    /// @explain 控えの形から入力への写し直し。同じ控えた形をもう計算していれば、その答えを返し、計算し直さない。
    pub(super) fn calc写し直し(&mut self, 控え: &編集時の控え) -> &変位の写し直し {
        let 入力 = self.入力;
        self.写し直しmap.entry(Arc::as_ptr(控え.形())).or_insert_with(|| 変位の写し直し::from形と入力(控え.形(), 入力))
    }
}
