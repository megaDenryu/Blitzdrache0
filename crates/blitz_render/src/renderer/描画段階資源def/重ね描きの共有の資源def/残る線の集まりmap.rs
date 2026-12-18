//! @explain @contract @purpose 残る線の集まりMap: レンダラーが重ね描きの層へ置いた残る線の集まりを、番号から、置いた出どころと集まりを探す型。外した集まりをGPUが使い終えるまで預かる破棄待ちの列も持つ。
//! 番号はこの型が置くたびに1つずつ進めて決め、外した番号もレンダラーの全体で使い直さない。番号を名指す操作は、置いた出どころと組で名指したときだけ集まりへ届く。
//! 外す・置き換える・出どころの分を全部外すの3つの操作は、外した集まりを列へ預けるところまでをこの型の中で行う。外した集まりのバッファは、過去のフレームで発行済みの描画がまだGPUで実行中でありうるため、その場で破棄しない。
//! 列を持ち主(`重ね描きの共有の資源`)でなくこの型に置くのは、外すたびに預けることが外す操作の一部であり、呼び出し元が預け忘れる形を残さないためである。
//! 列は描画束と同じく、提示まで到達したフレームの後の`update破棄待ち`で進行中フレーム数ぶん数えてから破棄し、提示が止まったときは呼び手が全作業を待ってから`破棄待ちを全て破棄する`で片付ける。

#[path = "残る線の集まりmap/集まりの置き換え先def.rs"]
mod 集まりの置き換え先def;

use 集まりの置き換え先def::集まりの置き換え先;

use std::collections::{BTreeMap, btree_map};

use crate::renderer::視点ごとの描画資源の表def::{破棄を待つ資源, 破棄待ちの列};
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::vulkan::重ね描き::残る線の集まり;
use crate::描画束id::描画束の出どころID;
use crate::残る線の集まりの番号;

struct 出どころが置いた集まり {
    出どころ: 描画束の出どころID,
    集まり: 残る線の集まり,
}

pub(super) struct 残る線の集まりMap {
    次の番号: 残る線の集まりの番号,
    集まりmap: BTreeMap<残る線の集まりの番号, 出どころが置いた集まり>, // 番号の昇順は置いた順であり、描く順にもなる
    破棄待ちの列: 破棄待ちの列<残る線の集まり>,                        // 外すと置き換えると出どころの分を全部外すで外し、GPUが使い終えるのを待つ集まり
}

impl 破棄を待つ資源 for 残る線の集まり {
    fn 破棄する(&self, device: &GPUデバイス) {
        残る線の集まり::破棄する(self, device);
    }
}

impl 残る線の集まりMap {
    pub(super) fn new() -> Self {
        Self {
            次の番号: 残る線の集まりの番号::new(),
            集まりmap: BTreeMap::new(),
            破棄待ちの列: 破棄待ちの列::default(),
        }
    }

    pub(super) fn 足す(&mut self, 出どころ: 描画束の出どころID, 集まり: 残る線の集まり) -> 残る線の集まりの番号 {
        let 番号 = self.次の番号;
        self.次の番号 = 番号.次の番号();
        self.集まりmap.insert(番号, 出どころが置いた集まり { 出どころ, 集まり });
        番号
    }

    /// @explain @purpose 名指した出どころが置いた、名指した番号の集まりを、置き換えるために探す。ほかの出どころが置いた番号と、外した番号では値を持たない。
    /// 呼び出し元は、置き換え先を得てから新しい集まりを作り、`set線の集まり`で入れ替える。出どころが持たない番号を、資源を作る前に拒めるようにするためである。
    pub(super) fn find集まりの置き換え先(&mut self, 出どころ: 描画束の出どころID, 番号: 残る線の集まりの番号) -> Option<集まりの置き換え先<'_>> {
        let 破棄待ちの列 = &mut self.破棄待ちの列;
        let 置いた集まり = self.集まりmap.get_mut(&番号).filter(|置いた集まり| 置いた集まり.出どころ == 出どころ)?;
        Some(集まりの置き換え先::from現在の集まりと破棄待ちの列(&mut 置いた集まり.集まり, 破棄待ちの列))
    }

    /// @explain 名指した出どころが置いた、名指した番号の集まりを外して破棄待ちの列へ預け、外したかを返す。ほかの出どころが置いた番号と、外した番号では何も外さず`false`を返す。
    pub(super) fn 外す(&mut self, 出どころ: 描画束の出どころID, 番号: 残る線の集まりの番号) -> bool {
        let btree_map::Entry::Occupied(置いた集まり) = self.集まりmap.entry(番号) else {
            return false;
        };
        if 置いた集まり.get().出どころ != 出どころ {
            return false;
        }
        self.破棄待ちの列.預ける(置いた集まり.remove().集まり);
        true
    }

    /// @explain 名指した出どころが置いた集まりを全部外し、破棄待ちの列へ預ける。
    pub(super) fn 出どころの集まりを全て外す(&mut self, 出どころ: 描画束の出どころID) {
        let 番号list: Vec<残る線の集まりの番号> = self.集まりmap.iter().filter(|(_, 置いた)| 置いた.出どころ == 出どころ).map(|(番号, _)| *番号).collect();
        for 置いた集まり in 番号list.into_iter().filter_map(|番号| self.集まりmap.remove(&番号)) {
            self.破棄待ちの列.預ける(置いた集まり.集まり);
        }
    }

    /// @explain 置いている集まりを、置いた順に取り出す。
    pub(super) fn iter集まり(&self) -> impl Iterator<Item = &残る線の集まり> {
        self.集まりmap.values().map(|置いた| &置いた.集まり)
    }

    pub(super) fn 線のある集まりがあるか(&self) -> bool {
        self.iter集まり().any(残る線の集まり::線があるか)
    }

    pub(super) fn 破棄待ちの件数(&self) -> usize {
        self.破棄待ちの列.件数()
    }

    /// @explain @contract 提示まで到達したフレームの後に1回呼び、外した集まりのうち、それを使った送信がGPUで終わったものを破棄する。
    pub(super) fn update破棄待ち(&mut self, device: &GPUデバイス) {
        self.破棄待ちの列.update提示した後(device);
    }

    /// @contract 外した集まりを全て破棄する。前提: GPUの全作業の完了を待ってから呼ぶ。
    pub(super) fn 破棄待ちを全て破棄する(&mut self, device: &GPUデバイス) {
        self.破棄待ちの列.全て破棄する(device);
    }

    /// @contract 破棄待ちの列の中身 → 置いている集まりの順に全部破棄して空にする。
    /// 前提: レンダラーの破棄時など、GPUの全作業の完了を待ってから呼ぶ。
    pub(super) fn 全て破棄する(&mut self, device: &GPUデバイス) {
        self.破棄待ちの列.全て破棄する(device);
        for 置いた in std::mem::take(&mut self.集まりmap).into_values() {
            置いた.集まり.破棄する(device);
        }
    }
}
