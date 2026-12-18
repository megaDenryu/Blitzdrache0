//! @explain @purpose 送った画像: 送った画像Map が持つ、レンダラーへ登録した編集する画像1枚の識別子と、前に送った区画の `Arc` の列。登録することと、前に送った区画と違う区画だけを送ることを受け持つ。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 画像ごとの表と、どの画像を登録し外すかと、登録を替えた世代は `送った画像Map` が持ち、このファイルは、画像1枚の登録と区画の送りだけを持つ。

use blitz_design::{MResult, MValueObject, M不変Data};
use blitz_editor_draw_bundle::描画束の借用;
use blitz_render::{レンダラーError, 編集する画像の区画, 編集する画像の識別子};

use super::super::モデルの表示Error;
use super::super::描画へ貸す区画の画素def::{to編集する画像の寸法, try_to編集する画像の区画};
use crate::仮の区画を重ねた画像def::仮の区画を重ねた画像;
use crate::送った区画List;

/// @explain 送った画像とは、登録した編集する画像の識別子と、格子の位置の順(行優先)に並べた、前に送った区画の `Arc` の列の組のことである。送るたびに書き換わるため、設計解釈マーカーを付けない。
pub(super) struct 送った画像 {
    描画の画像: 編集する画像の識別子,
    区画list: 送った区画List, // 区画の `Arc` を持つので、送った後にファイルが手放しても番地は使い回されない
}

/// @explain 違う区画を送るResultとは、登録済みの送った画像へ違う区画を送ろうとした結果が、違う区画を送り終えたか、寸法が違うので送れなかったか(呼び手が画像を外して登録し直す)の区別のことである。
#[must_use]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 違う区画を送るResult {
    送り終えた,
    寸法が違うので送れなかった,
}

impl M不変Data for 違う区画を送るResult {}
impl MValueObject for 違う区画を送るResult {}
impl MResult for 違う区画を送るResult {}

impl 送った画像 {
    /// @explain ファイルの区画に仮の区画を重ねた区画の列で、画像を登録する。画素はコピーせず、全画素の配列も組まない。
    pub(super) fn try_登録する(借用: &mut 描画束の借用<'_>, 画像: 仮の区画を重ねた画像<'_>) -> Result<Self, モデルの表示Error> {
        let 描画の区画list = 画像
            .iter区画()
            .map(|(位置, 区画)| try_to編集する画像の区画(位置, 区画))
            .collect::<Result<Vec<編集する画像の区画>, レンダラーError>>()
            .map_err(モデルの表示Error::画像をレンダラーへ送れなかった)?;
        let 描画の画像 = 借用
            .編集する画像の登録簿mut()
            .try_編集する画像を登録する(to編集する画像の寸法(画像.寸法()), &描画の区画list)
            .map_err(モデルの表示Error::画像をレンダラーへ送れなかった)?;
        Ok(Self {
            描画の画像,
            区画list: 送った区画List::from画像(画像),
        })
    }

    pub(super) fn 描画の画像(&self) -> 編集する画像の識別子 {
        self.描画の画像
    }

    /// @explain 前に送った区画と `Arc` が違う区画だけを、1回の書き換えで送る。違う区画が無ければ何もしない。送れたときだけ、送った区画を覚え直す。寸法が違えば送らず、全体を登録し直すよう呼び手へ答える。
    pub(super) fn try_違う区画を送る(&mut self, 借用: &mut 描画束の借用<'_>, 画像: 仮の区画を重ねた画像<'_>) -> Result<違う区画を送るResult, モデルの表示Error> {
        let Some(違う区画) = self.区画list.iter違う区画(画像) else {
            return Ok(違う区画を送るResult::寸法が違うので送れなかった);
        };
        let mut 違う区画list = Vec::new();
        let mut 描画の区画list = Vec::new();
        for 変更区画 in 違う区画 {
            描画の区画list.push(try_to編集する画像の区画(変更区画.位置(), 変更区画.区画()).map_err(モデルの表示Error::画像をレンダラーへ送れなかった)?);
            違う区画list.push(変更区画);
        }
        if 描画の区画list.is_empty() {
            return Ok(違う区画を送るResult::送り終えた);
        }
        借用
            .編集する画像の登録簿mut()
            .try_編集する画像の区画を書き換える(self.描画の画像, &描画の区画list)
            .map_err(モデルの表示Error::画像をレンダラーへ送れなかった)?;
        for 変更区画 in 違う区画list {
            変更区画.送った区画を更新する();
        }
        Ok(違う区画を送るResult::送り終えた)
    }
}
