//! @explain @purpose 選んでいない形の材質の控え: 物のモードで材質付きで描いた選んでいない形1つの、材質スロットの割り振りと、描画束の材質を作ったときの材質Mapと画像の登録の世代と、その材質が参照する画像の集合。
//! 画像は、映しているプレハブの形の表示が持つ1つの送った画像Map(`送った画像Map`)へ、選んでいる形と同じ登録で送る。描画束の材質は、材質Mapの `Arc` か画像の登録の世代が替わったときだけ作り直す(材質の値を変えたときと、画像を外して描画の画像の識別子が替わりうるとき)。替わらないあいだは、描くたびに何もしない。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): ゲームオブジェクト1つの描画束と描いた結果は `薄く描く形の描画状態` が持ち、このファイルは、材質付きで描くときの割り振りと材質の作り方と、作り直すかの判定だけを持つ。

use std::collections::BTreeSet;
use std::sync::Arc;

use blitz_editor_draw_bundle::描画束の借用;
use blitz_model_editing_core::{位相つきのメッシュ, 材質Map, 画像の識別子};
use blitz_model_runtime_mesh::材質スロットの割り振り;

use super::super::モデルの表示Error;
use super::super::描画束の材質list::描画束の材質List;
use super::super::送った画像map::{画像の登録の世代, 送った画像Map};
use crate::シーンビューで扱う形def::扱う形の材質と画像;

/// @explain 選んでいない形の材質の控えとは、材質スロットの割り振りと、描画束の材質を作ったときの材質Mapと画像の登録の世代と、割り振りのスロットが使う材質が参照する画像の集合の組のことである。作り直すたびに書き換わるため、設計解釈マーカーを付けない。
pub(super) struct 選んでいない形の材質の控え {
    割り振り: 材質スロットの割り振り,
    材質map: Arc<材質Map>,  // 描画束の材質を作ったときの材質Map。Arc を持つので、手放された番地を取り違えない
    世代: 画像の登録の世代, // 描画束の材質を作ったときの、画像の登録の世代
    参照する画像set: BTreeSet<画像の識別子>,
}

impl 選んでいない形の材質の控え {
    /// @explain @contract メッシュの面の材質の列で割り振る。材質はまだ作らない。スロットの数が上限を超えれば断る。
    pub(super) fn try_fromメッシュと材質map(メッシュ: &位相つきのメッシュ, 材質map: &Arc<材質Map>) -> Result<Self, モデルの表示Error> {
        let 割り振り = 材質スロットの割り振り::try_from面の材質list(メッシュ.属性map().面の材質list(), メッシュ.面list().len())?;
        let 参照する画像set = 描画束の材質List::find参照する画像set(&割り振り, 材質map);
        Ok(Self {
            割り振り,
            材質map: Arc::clone(材質map),
            世代: 画像の登録の世代::default(),
            参照する画像set,
        })
    }

    pub(super) fn 割り振り(&self) -> &材質スロットの割り振り {
        &self.割り振り
    }

    /// @explain 描画束の材質を作ったときから、材質Mapの `Arc` か画像の登録の世代が替わったか。
    pub(super) fn 材質を作り直すか(&self, 材質と画像: &扱う形の材質と画像<'_>, 送った画像: &送った画像Map) -> bool {
        !Arc::ptr_eq(&self.材質map, 材質と画像.材質map()) || self.世代 != 送った画像.世代()
    }

    /// @explain @contract 今の材質Mapで参照する画像を求め直し、その画像のうち登録していないものを登録し、登録した画像を宣言に使う描画束の材質を作り、作ったときの材質Mapと世代を覚える。区画は比べない(描く前に送った画像Mapが送り終えている)。
    pub(super) fn try_送って材質を作る(&mut self, 材質と画像: &扱う形の材質と画像<'_>, 送った画像: &mut 送った画像Map, 借用: &mut 描画束の借用<'_>) -> Result<描画束の材質List, モデルの表示Error> {
        if !Arc::ptr_eq(&self.材質map, 材質と画像.材質map()) {
            self.材質map = Arc::clone(材質と画像.材質map());
            self.参照する画像set = 描画束の材質List::find参照する画像set(&self.割り振り, &self.材質map);
        }
        送った画像.try_まだ登録していない画像を登録する(借用, 材質と画像, &self.参照する画像set)?;
        let 材質 = 描画束の材質List::try_from割り振りと材質map(&self.割り振り, &self.材質map, 送った画像)?;
        self.世代 = 送った画像.世代();
        Ok(材質)
    }

    pub(super) fn iter参照する画像(&self) -> impl Iterator<Item = 画像の識別子> + '_ {
        self.参照する画像set.iter().copied()
    }
}
