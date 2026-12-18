//! @explain @purpose @see 現在読み込まれている全ての描画束の材質を、資源表世代を何度でも作り直せる形で保持する台帳。
//! 担当するのは、材質・テクスチャ・画像へ安定IDを発番することと、束の追加と解除で保持する材質を出し入れすることである。
//!
//! CPU側の画素を保持するのは、資源表世代がレイアウトを固定したまま丸ごと作り直される設計だからである。
//! 束が1つ増えるたびに全材質を梱包し直すため、素材を捨ててしまうと作り直せない。テクスチャを持たない材質は
//! 画素を1バイトも保持しない(「無し」は正準の既定テクスチャが引き受けるため素材を要さない)。
//! `束別`の並びが梱包の順であり、そのまま世代内のレコード添字の並びになる。
//! 束ごとの列の保持は`entry`、材質1件の形と出入りは`保持材質`、役割ごとのテクスチャ1枚の形は`保持テクスチャdef`、IDの発番と画像の重複除去は`minting`にある。
//! 参照: `_doc/設計/GPU資源束縛の分離と索引化.md`「材質レコードとテクスチャ台帳」

#[path = "registration/entry.rs"]
mod entry;
#[path = "registration/minting.rs"]
mod minting;
#[path = "registration/保持テクスチャdef.rs"]
mod 保持テクスチャdef;
#[path = "registration/保持材質.rs"]
mod 保持材質;

use crate::描画シーン素材def::描画束の材質の材料;
use crate::描画束id::{描画束ID, 描画束の中の対象};
use crate::編集する画像def::編集する画像の識別子;

use super::テクスチャid::テクスチャID;
use super::梱包対象材質::梱包対象材質;

use minting::安定IDの発番器;

pub(in crate::vulkan::材質資源表) use entry::描画対象別の材質ID;
pub(crate) use entry::束の保持材質;

pub(in crate::vulkan::材質資源表) struct 材質登録簿 {
    束別: Vec<(描画束ID, 束の保持材質)>, // 束ごとの保持材質
    発番: 安定IDの発番器,
}

impl 材質登録簿 {
    pub(in crate::vulkan::材質資源表) fn new() -> Self {
        Self {
            束別: Vec::new(), 発番: 安定IDの発番器::new()
        }
    }

    /// @explain @contract 束1つぶんの材質を保持し、描画対象ごと材質スロットごとに発番した大域材質IDを返す。
    /// 注意: 同じ束IDを解除せずに登録するのは呼び出し元のバグである。通すと解除で片方だけが消える。
    pub(in crate::vulkan::材質資源表) fn 束を登録する(&mut self, 束id: 描画束ID, 材料: 描画束の材質の材料<'_>) -> Vec<描画対象別の材質ID> {
        assert!(!self.束別.iter().any(|(既存, _)| *既存 == 束id), "同じ描画束{}の材質を解除せずに二重登録した", 束id.番号を返す());
        let 保持 = 束の保持材質::from材料(&mut self.発番, 材料);
        let 材質idlist = 保持.描画対象別の材質id一覧();
        self.束別.push((束id, 保持));
        材質idlist
    }

    /// @explain @contract 該当する束の保持材質を捨てる。無ければ`false`を返す。解除済みの束を再び解除しても異常ではない。
    pub(in crate::vulkan::材質資源表) fn 束を解除する(&mut self, 束id: 描画束ID) -> bool {
        self.束を取り外す(束id).is_some()
    }

    /// @explain @purpose @contract 該当する束の保持材質を、列の中の位置と一緒に所有権ごと取り出す。位置を返すのは、差し替えが失敗したときに
    /// 取り外す前とまったく同じ順へ戻すためである。列は梱包の順であり、順が変わると材質レコード添字も変わる。
    pub(in crate::vulkan::材質資源表) fn 束を取り外す(&mut self, 束id: 描画束ID) -> Option<(usize, 束の保持材質)> {
        let 位置 = self.束別.iter().position(|(既存, _)| *既存 == 束id)?;
        Some((位置, self.束別.remove(位置).1))
    }

    /// @explain @contract 取り外した保持材質を元の位置へ戻す。注意: 同じ束IDが既にあるところへ戻すのは呼び出し元のバグである。
    pub(in crate::vulkan::材質資源表) fn 束を位置へ戻す(&mut self, 位置: usize, 束id: 描画束ID, 保持: 束の保持材質) {
        assert!(!self.束別.iter().any(|(既存, _)| *既存 == 束id), "取り外していない描画束{}へ保持材質を戻そうとした", 束id.番号を返す());
        assert!(位置 <= self.束別.len(), "取り外したときの位置が現在の列の外だった");
        self.束別.insert(位置, (束id, 保持));
    }

    /// @explain @contract 名指した描画対象が毎フレーム書き換える地表の層の重みのテクスチャIDを、材質スロットの並び順に返す。
    /// 登録の無い束か、束に無い描画対象なら1件も返さない。
    pub(in crate::vulkan::材質資源表) fn 書き換える重みのテクスチャid一覧(&self, 対象: 描画束の中の対象) -> impl Iterator<Item = テクスチャID> + '_ {
        self.束別
            .iter()
            .filter(move |(束id, _)| *束id == 対象.描画束の番号())
            .flat_map(move |(_, 保持)| 保持.書き換える重みのテクスチャid一覧(対象.描画対象の添字()))
    }

    /// @explain 保持中の材質が基本色として借りている編集する画像。重なりを含みうる。
    pub(in crate::vulkan::材質資源表) fn iter参照中の画像(&self) -> impl Iterator<Item = 編集する画像の識別子> + '_ {
        self.束別.iter().flat_map(|(_, 保持)| 保持.iter参照中の画像())
    }

    /// @contract @explain GPUの画像を破棄した編集する画像の、画像IDへの対応を消す。前提: 保持中のどの材質もその画像を借りていない。
    pub(in crate::vulkan::材質資源表) fn 破棄した画像の対応を消す(&mut self, 破棄した画像list: &[編集する画像の識別子]) {
        self.発番.破棄した画像の対応を消す(破棄した画像list);
    }

    pub(in crate::vulkan::材質資源表) fn 全て解除する(&mut self) {
        self.束別.clear();
    }

    /// @explain 保持中の全材質を、世代の構築が受け取る梱包対象材質の列として借りる。
    pub(in crate::vulkan::材質資源表) fn 梱包対象を並べる(&self) -> Vec<梱包対象材質<'_>> {
        self.束別.iter().flat_map(|(_, 保持)| 保持.梱包対象を並べる()).collect()
    }
}
