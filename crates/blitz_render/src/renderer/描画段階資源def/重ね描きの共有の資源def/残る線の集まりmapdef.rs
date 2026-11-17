//! 残る線の集まりMap: レンダラーが重ね描きの層へ置いた残る線の集まりを、番号から、置いた出どころと集まりへ引く型。
//! 番号はこの型が置くたびに1つずつ進めて決め、外した番号もレンダラーの全体で使い直さない。番号を名指す操作は、置いた出どころと組で名指したときだけ集まりへ届く。
//! 外した集まりは呼び出し元へ返すだけであり、GPUが使い終えるまで預かるのは持ち主(`重ね描きの共有の資源`)の破棄待ちの列である。

use std::collections::BTreeMap;

use crate::draw_bundle_id::描画束の出どころID;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::重ね描き::残る線の集まり;
use crate::残る線の集まりの番号;

/// 置いた出どころと、その出どころが置いた残る線の集まりの組。
struct 出どころが置いた集まり {
    出どころ: 描画束の出どころID,
    集まり: 残る線の集まり,
}

pub(super) struct 残る線の集まりMap {
    次の番号: 残る線の集まりの番号,
    集まりmap: BTreeMap<残る線の集まりの番号, 出どころが置いた集まり>, // 番号の昇順は置いた順であり、描く順にもなる
}

impl 残る線の集まりMap {
    /// 集まりを1つも置いていない値を作る。
    pub(super) fn new() -> Self {
        Self {
            次の番号: 残る線の集まりの番号::最初の番号(),
            集まりmap: BTreeMap::new(),
        }
    }

    /// 出どころが置いた集まりを足し、新しい番号を返す。
    pub(super) fn 足す(&mut self, 出どころ: 描画束の出どころID, 集まり: 残る線の集まり) -> 残る線の集まりの番号 {
        let 番号 = self.次の番号;
        self.次の番号 = 番号.次の番号();
        self.集まりmap.insert(番号, 出どころが置いた集まり { 出どころ, 集まり });
        番号
    }

    /// 名指した出どころが置いた、名指した番号の集まりを書き換えるために貸す。ほかの出どころが置いた番号と、外した番号では値を持たない。
    pub(super) fn find出どころの集まりmut(&mut self, 出どころ: 描画束の出どころID, 番号: 残る線の集まりの番号) -> Option<&mut 残る線の集まり> {
        self.集まりmap.get_mut(&番号).filter(|置いた| 置いた.出どころ == 出どころ).map(|置いた| &mut 置いた.集まり)
    }

    /// 名指した出どころが置いた、名指した番号の集まりを外して返す。ほかの出どころが置いた番号と、外した番号では何も外さない。
    pub(super) fn take出どころの集まり(&mut self, 出どころ: 描画束の出どころID, 番号: 残る線の集まりの番号) -> Option<残る線の集まり> {
        let 出どころが置いたか = self.集まりmap.get(&番号).is_some_and(|置いた| 置いた.出どころ == 出どころ);
        if !出どころが置いたか {
            return None;
        }
        self.集まりmap.remove(&番号).map(|置いた| 置いた.集まり)
    }

    /// 名指した出どころが置いた集まりを全部外し、置いた順に返す。
    pub(super) fn take出どころの集まりlist(&mut self, 出どころ: 描画束の出どころID) -> Vec<残る線の集まり> {
        let 番号list: Vec<残る線の集まりの番号> = self.集まりmap.iter().filter(|(_, 置いた)| 置いた.出どころ == 出どころ).map(|(番号, _)| *番号).collect();
        番号list.into_iter().filter_map(|番号| self.集まりmap.remove(&番号)).map(|置いた| 置いた.集まり).collect()
    }

    /// 置いている集まりを、置いた順に取り出す。
    pub(super) fn iter集まり(&self) -> impl Iterator<Item = &残る線の集まり> {
        self.集まりmap.values().map(|置いた| &置いた.集まり)
    }

    /// 描く線を1本以上持つ集まりを置いているか。
    pub(super) fn 線のある集まりがあるか(&self) -> bool {
        self.iter集まり().any(残る線の集まり::線があるか)
    }

    /// 置いている集まりを全部破棄して空にする。
    /// 前提: 呼び出し元はGPUの全作業の完了を待った(レンダラーの破棄)。
    pub(super) fn 全て破棄する(&mut self, device: &GPUデバイス) {
        for 置いた in std::mem::take(&mut self.集まりmap).into_values() {
            置いた.集まり.破棄する(device);
        }
    }
}
