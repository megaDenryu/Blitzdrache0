//! ノードの材料: 契約a1 の1。取り込むシーンのノード1つを、ゲームオブジェクトにするための材料。

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::{ゲームオブジェクトの名前, ローカル変換};

use crate::{ノードの親, 形の材料の番号};

/// ノードの材料とは、取り込むシーンのノード1つの、親・名前・ローカル変換・指す形の材料の番号(有るか無いか)のことである。列は先行順であり、親は列の中の前のノードか取り込む根である。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ノードの材料 {
    親: ノードの親,
    名前: ゲームオブジェクトの名前,
    ローカル変換: ローカル変換,
    形: Option<形の材料の番号>,
}

impl M不変Data for ノードの材料 {}
impl MValueObject for ノードの材料 {}

impl ノードの材料 {
    /// 親・名前・ローカル変換・指す形から作る。
    pub(crate) fn from親と名前と変換と形(親: ノードの親, 名前: ゲームオブジェクトの名前, ローカル変換: ローカル変換, 形: Option<形の材料の番号>) -> Self {
        Self { 親, 名前, ローカル変換, 形 }
    }

    /// 親。
    pub(crate) fn 親(&self) -> ノードの親 {
        self.親
    }

    /// ゲームオブジェクトの名前。
    pub(crate) fn 名前(&self) -> &ゲームオブジェクトの名前 {
        &self.名前
    }

    /// 親の空間でのローカル変換(鏡写しの規則を反映済み)。
    pub(crate) fn ローカル変換(&self) -> ローカル変換 {
        self.ローカル変換
    }

    /// 指す形の材料の番号。形を持たないノードは None を返す。
    pub(crate) fn 形(&self) -> Option<形の材料の番号> {
        self.形
    }
}
