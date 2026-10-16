//! 束の追加と解除。触れるのは`チャンク一覧`・`破棄待ち`・`実破棄済みid一覧`の3フィールドと、束を作る番号の`次の束の版`と、中身が変わったことを知らせる`世代`だけで、束がはじめの3つを移る規律をここが持つ。
//! 束へ付けていたスキンと布も、束と一緒に破棄待ちを移る。
//!
//! 解除された束をその場で破棄しないのは、過去のフレームで発行済みの描画コマンドがまだGPUで実行中でありうるためである。
//! 解除予約は描画発行より前に行うため、予約した時点でその束を使う新しい描画は発行されない。残るのは発行済みのものだけで、それらは進行中フレーム数ぶんのフレームが進めば必ず完了している(同じスロットを再び使うときにフェンスを待つため)。
//! したがって`進行中フレーム数`回の`update破棄待ち`を経てから破棄する。
//! 同じ束IDの内容を入れ替える差し替えは`replace`にある。

#[path = "bundle_lifecycle/pending_bundle.rs"]
mod pending_bundle;
#[path = "bundle_lifecycle/replace.rs"]
mod replace;

use super::create::束追加材料;
use super::シーン描画資源;
use super::チャンク描画資源def::チャンク描画資源;
use crate::draw_bundle_id::描画束ID;
use crate::error::レンダラーError;
use crate::renderer::描画束置き場def::描画対象に付けたスキンと布def::スキンと布の資源;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::描画対象素材def::描画対象素材;

pub(in crate::renderer) use pending_bundle::破棄待ち束;

impl シーン描画資源 {
    /// 注意: 同じIDの束を解除せずに追加するのは呼び出し元のバグである。上書きを許すと旧い束のGPU資源を辿れなくなり漏れるため、回復可能な失敗ではなく破られた不変条件として扱う。
    pub(in crate::renderer) fn try_束を追加する(&mut self, 確保係: &GPU資源の確保係<'_>, 材料: 束追加材料<'_>, id: 描画束ID, 描画対象一覧: &[描画対象素材]) -> Result<(), レンダラーError> {
        assert!(!self.チャンク一覧.iter().any(|束| 束.id() == id), "同じ束ID{}を解除せずに二重追加した", id.番号を返す());
        let 束 = チャンク描画資源::try_new(確保係, 材料, id, self.次の束の版, 描画対象一覧)?;
        self.次の束の版 += 1;
        self.チャンク一覧.push(束);
        self.世代 = self.世代.次の世代();
        Ok(())
    }

    /// 束を描画対象から外し、その束へ付けていたスキンと布と一緒に破棄待ちへ移す。実際の破棄は`update破棄待ち`が行う。
    /// 該当するIDが無ければ`false`を返す。呼び出し元が解除済みの束を再び解除しても異常ではない。
    pub(in crate::renderer) fn 束を解除予約する(&mut self, id: 描画束ID, 付けていたスキンと布: スキンと布の資源) -> bool {
        let Some(位置) = self.チャンク一覧.iter().position(|束| 束.id() == id) else {
            付けていたスキンと布.空であることを確かめる();
            return false;
        };
        let 束 = self.チャンク一覧.remove(位置);
        self.破棄待ち.push(破棄待ち束::from解除予約(束, 付けていたスキンと布));
        self.世代 = self.世代.次の世代();
        true
    }

    pub(in crate::renderer) fn 破棄待ち件数(&self) -> usize {
        self.破棄待ち.len()
    }

    pub(in crate::renderer) fn 破棄待ちの布の件数を数える(&self) -> usize {
        self.破棄待ち.iter().filter(|待ち| 待ち.布を預かっているか()).count()
    }

    /// 前提: 呼び出し元がGPUの全作業完了を待ってから呼ぶ。提示が止まって`update破棄待ち`が呼ばれない間に溜まった束を、フレームの進行に頼らず解放するための経路である。
    pub(in crate::renderer) fn 破棄待ちを全て破棄する(&mut self, device: &GPUデバイス) {
        for 待ち in self.破棄待ち.drain(..) {
            self.実破棄済みid一覧.push(待ち.破棄してその束の識別子を返す(device));
        }
    }

    /// 前提: 1フレームにつきちょうど1回、描画発行の前に呼ぶ。呼ばないと破棄待ちが解放されず、多く呼ぶとGPU使用中の破棄になる。
    pub(in crate::renderer) fn update破棄待ち(&mut self, device: &GPUデバイス) {
        let mut 残す = Vec::with_capacity(self.破棄待ち.len());
        for mut 待ち in self.破棄待ち.drain(..) {
            if 待ち.update() {
                self.実破棄済みid一覧.push(待ち.破棄してその束の識別子を返す(device));
            } else {
                残す.push(待ち);
            }
        }
        self.破棄待ち = 残す;
    }

    /// 実際に破棄し終えた束のIDを受け皿へ移して空にする。資源の会計を実破棄の時点で減らす唯一の観測点である。
    pub(in crate::renderer) fn 実破棄済みを引き取る(&mut self, 受け皿: &mut Vec<描画束ID>) {
        受け皿.append(&mut self.実破棄済みid一覧);
    }
}
