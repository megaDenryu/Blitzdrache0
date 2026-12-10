//! 読んだノード: シーンの木をたどって得た、ノード1つの情報。メッシュを形にする前の段階で、ノードの材料の元になる。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::{ゲームオブジェクトの名前, ローカル変換};

use crate::{ノードの親, 鏡写しの偶奇};

/// 読んだノードとは、シーンの木を先行順にたどって得た、ノード1つの情報のことである。指すメッシュを形へ変える前の段階の値であり、クレートの外へ出さない。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 読んだノード {
    親: ノードの親,
    偶奇: 鏡写しの偶奇,
    名前: ゲームオブジェクトの名前,
    ローカル変換: ローカル変換,
    gltfのメッシュの番号: Option<usize>,
}

impl M不変Data for 読んだノード {}
impl MValueObject for 読んだノード {}

impl 読んだノード {
    /// 親・根から自分までの鏡写しの偶奇・名前・鏡写しの規則を反映したローカル変換・指す glTF のメッシュの番号(有れば)から作る。
    pub(crate) fn from親と偶奇と名前と変換とメッシュ(
        親: ノードの親, 偶奇: 鏡写しの偶奇, 名前: ゲームオブジェクトの名前, ローカル変換: ローカル変換, gltfのメッシュの番号: Option<usize>
    ) -> Self {
        Self {
            親,
            偶奇,
            名前,
            ローカル変換,
            gltfのメッシュの番号,
        }
    }

    /// 親。
    pub(crate) fn 親(&self) -> ノードの親 {
        self.親
    }

    /// 根から自分までの鏡写しの偶奇。
    pub(crate) fn 偶奇(&self) -> 鏡写しの偶奇 {
        self.偶奇
    }

    /// ゲームオブジェクトの名前。
    pub(crate) fn 名前(&self) -> &ゲームオブジェクトの名前 {
        &self.名前
    }

    /// 鏡写しの規則を反映したローカル変換。
    pub(crate) fn ローカル変換(&self) -> ローカル変換 {
        self.ローカル変換
    }

    /// 指す glTF のメッシュの番号。メッシュを持たないノードは None を返す。
    pub(crate) fn gltfのメッシュの番号(&self) -> Option<usize> {
        self.gltfのメッシュの番号
    }
}
