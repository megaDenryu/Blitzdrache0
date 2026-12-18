//! @explain @purpose @contract @see 束の追加と解除と、描画束の出どころの開け閉め。触れるのは`チャンク一覧`・`破棄待ち`・`出どころmap`の3フィールドと、束の版を採番する`次の束の版`と、中身が変わったことを知らせる`世代`だけであり、束がはじめの3つの間を移り変わる規律をここが持つ。
//! 束は自分を足した出どころを覚えている。解除は名指した出どころの束だけを外し、実破棄の通知はその束の出どころの列へ積む(出どころが既に閉じていれば捨てる)。
//! 束へ付けていたスキンと布も、束と一緒に破棄待ちへ移る。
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
use crate::error::{レンダラーError, 描画束の追加Error};
use crate::renderer::描画束一覧def::描画対象に付けたスキンと布def::スキンと布の資源;
use crate::vulkan::allocator::GPU資源の確保係;
use crate::vulkan::gpuデバイス::GPUデバイス;
use crate::描画対象素材def::描画対象素材;
use crate::描画束id::{描画束ID, 描画束の出どころID};

pub(in crate::renderer) use pending_bundle::破棄待ち束;

impl シーン描画資源 {
    pub(in crate::renderer) fn 出どころを開く(&mut self) -> 描画束の出どころID {
        self.出どころmap.出どころを開く()
    }

    /// @explain @contract 出どころをMapから消し、その出どころが足した束のIDのListを返す。返した束の解除(スキンと布と材質を含む)は呼び出し元が行う。
    /// 出どころを先に消すため、返した束が後で実破棄されたときの知らせはどの列にも積まれない。
    pub(in crate::renderer) fn 出どころを閉じて描画束idのlistを返す(&mut self, 出どころ: 描画束の出どころID) -> Vec<描画束ID> {
        self.出どころmap.出どころを閉じる(出どころ);
        self.チャンク一覧.iter().filter(|束| 束.出どころ() == 出どころ).map(|束| 束.id()).collect()
    }

    /// @explain @contract 出どころへ束を足してよいかを、資源を1つも作る前に確認する。出どころが開いていないか、別の出どころが同じ束IDを持っていれば型付きのエラーで返す。
    /// 注意: 同じ出どころの中で同じIDの束を解除せずに足すのは呼び出し元のバグであり、破られた不変条件として停止する。
    pub(in crate::renderer) fn check描画束を出どころへ足せること(&self, 出どころ: 描画束の出どころID, id: 描画束ID) -> Result<(), 描画束の追加Error> {
        if !self.出どころmap.開いているか(出どころ) {
            return Err(描画束の追加Error::開いていない出どころ(出どころ));
        }
        match self.チャンク一覧.iter().find(|束| 束.id() == id) {
            None => Ok(()),
            Some(束) if 束.出どころ() == 出どころ => panic!("同じ束ID{}を同じ出どころ{}で解除せずに二重追加した", id.番号を返す(), 出どころ.番号を返す()),
            Some(束) => Err(描画束の追加Error::別の出どころが持つ描画束ID {
                束: id, 持っている出どころ: 束.出どころ()
            }),
        }
    }

    /// @explain @purpose 名指した出どころが開いているか。重ね描きの層へ残る線の集まりを置くときに、閉じた出どころと開いていない出どころを拒むために使う。
    #[cfg(feature = "重ね描き")]
    pub(in crate::renderer) fn 出どころが開いているか(&self, 出どころ: 描画束の出どころID) -> bool {
        self.出どころmap.開いているか(出どころ)
    }

    /// @explain @purpose 名指した出どころが名指した束IDの束を持つか。出どころの外の束を解除と差し替えから守るために使う。
    pub(in crate::renderer) fn 出どころが描画束を持つか(&self, 出どころ: 描画束の出どころID, id: 描画束ID) -> bool {
        self.チャンク一覧.iter().any(|束| 束.id() == id && 束.出どころ() == 出どころ)
    }

    /// @explain @purpose 名指した束IDの束を、名指した出どころとは別の出どころが持っていれば、その持っている出どころを返す。頂点と重みの受け取りが、出どころの外の束へ書くのを拒むために使う。
    pub(in crate::renderer) fn find描画束を持つ別の出どころ(&self, 出どころ: 描画束の出どころID, id: 描画束ID) -> Option<描画束の出どころID> {
        self.チャンク一覧.iter().find(|束| 束.id() == id && 束.出どころ() != 出どころ).map(|束| 束.出どころ())
    }

    /// @contract @purpose 注意: 同じIDの束を解除せずに追加するのは呼び出し元のバグである。上書きを許すと古い束のGPU資源を辿れなくなって漏れるため、回復可能な失敗ではなく破られた不変条件として扱う。
    pub(in crate::renderer) fn try_束を追加する(&mut self, 確保係: &GPU資源の確保係<'_>, 材料: 束追加材料<'_>, id: 描画束ID, 描画対象一覧: &[描画対象素材]) -> Result<(), レンダラーError> {
        assert!(!self.チャンク一覧.iter().any(|束| 束.id() == id), "同じ束ID{}を解除せずに二重追加した", id.番号を返す());
        let 束 = チャンク描画資源::try_new(確保係, 材料, id, self.次の束の版, 描画対象一覧)?;
        self.次の束の版 += 1;
        self.チャンク一覧.push(束);
        self.世代 = self.世代.次の世代();
        Ok(())
    }

    /// @explain @contract 名指した出どころの束を描画対象から外し、その束へ付けていたスキンと布と一緒に破棄待ちへ移す。実際の破棄は`update破棄待ち`が行う。
    /// 名指した出どころにそのIDの束が無ければ`false`を返す。呼び出し元が解除済みの束を再び解除しても異常ではない。
    pub(in crate::renderer) fn 束を解除予約する(&mut self, 出どころ: 描画束の出どころID, id: 描画束ID, 付けていたスキンと布: スキンと布の資源) -> bool {
        let Some(位置) = self.チャンク一覧.iter().position(|束| 束.id() == id && 束.出どころ() == 出どころ) else {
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

    /// @contract @purpose 前提: 呼び出し元がGPUの全作業完了を待ってから呼ぶ。提示が止まって`update破棄待ち`が呼ばれない間に溜まった束を、フレームの進行に頼らず解放するための経路である。
    pub(in crate::renderer) fn 破棄待ちを全て破棄する(&mut self, device: &GPUデバイス) {
        for 待ち in self.破棄待ち.drain(..) {
            待ち.破棄して出どころmapへ積む(device, &mut self.出どころmap);
        }
    }

    /// @contract 前提: 1フレームにつきちょうど1回、描画発行の前に呼ぶ。呼ばないと破棄待ちが解放されず、多く呼ぶとGPU使用中の破棄になる。
    pub(in crate::renderer) fn update破棄待ち(&mut self, device: &GPUデバイス) {
        let mut 残す = Vec::with_capacity(self.破棄待ち.len());
        for mut 待ち in self.破棄待ち.drain(..) {
            if 待ち.update() {
                待ち.破棄して出どころmapへ積む(device, &mut self.出どころmap);
            } else {
                残す.push(待ち);
            }
        }
        self.破棄待ち = 残す;
    }

    /// @explain @contract 名指した出どころで実際に破棄し終えた束のIDを受け皿へ移して空にする。資源の会計を実破棄の時点で減らす唯一の観測点である。
    pub(in crate::renderer) fn 実破棄済みを引き取る(&mut self, 出どころ: 描画束の出どころID, 受け皿: &mut Vec<描画束ID>) {
        self.出どころmap.実破棄済みを引き取る(出どころ, 受け皿);
    }
}
