//! ギズモのドラッグ: ギズモの取っ手をつまんでから放すまでの、つまんだシーンビューの番号と、つまみと、つまんだ時点のTransformと、動かした今のTransformの組。
//! 動かした今のTransformは、毎回つまんだ時点のTransformへつまんでからの移りを当てて求める。移りを積み重ねないため、Esc で元へ戻せ、丸めが溜まらない。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の5・6。

use blitz_chunk_editing_core::選んでいる配置情報のTransform;
use blitz_chunk_editing_view::{ギズモのつかみ, ギズモの取っ手, ギズモの図形, 視線の光線, 選んでいる配置情報のTransformのギズモ};
use blitz_editor_view::シーンビューの番号;

/// ギズモのドラッグとは、つまんだシーンビューの番号と、ギズモのつかみと、つまんだ時点のTransformと、動かした今のTransformの組のことである。
pub(super) struct ギズモのドラッグ {
    番号: シーンビューの番号,
    つかみ: ギズモのつかみ,
    元: 選んでいる配置情報のTransform,
    今: 選んでいる配置情報のTransform,
}

impl ギズモのドラッグ {
    /// つまんだシーンビューと取っ手と、その時点の図形とつまんだときの光線とTransformから作る。つまんだ光線が軸の直線か輪の面と平行に近く、つまみの基準が決まらなければ無い。
    pub(super) fn try_new(番号: シーンビューの番号, 取っ手: ギズモの取っ手, 図形: &ギズモの図形, つまんだ光線: &視線の光線, transform: 選んでいる配置情報のTransform) -> Option<Self> {
        Some(Self {
            番号,
            つかみ: ギズモのつかみ::try_new(取っ手, 図形, つまんだ光線)?,
            今: transform.clone(),
            元: transform,
        })
    }

    /// つまんだシーンビューの番号。
    pub(super) fn 番号(&self) -> シーンビューの番号 {
        self.番号
    }

    /// つまんでいる取っ手。
    pub(super) fn つかんでいる取っ手(&self) -> ギズモの取っ手 {
        self.つかみ.取っ手()
    }

    /// 動かした今のTransform。
    pub(super) fn 今(&self) -> &選んでいる配置情報のTransform {
        &self.今
    }

    /// 動かした今のTransformを置き換える。
    pub(super) fn set今(&mut self, 今: 選んでいる配置情報のTransform) {
        self.今 = 今;
    }

    /// 今のカーソルの光線へ、つまんだ時点のTransformから移りを当てて求めた動かした先。移りが決まらないか、型が取っ手を持たなければ無い。
    pub(super) fn try_動かした先(&self, 光線: &視線の光線) -> Option<選んでいる配置情報のTransform> {
        self.元.try_ギズモの移りを当てた(&self.つかみ.try_移りを求める(光線)?)
    }

    /// つまんだ時点から動かしていれば、動かした今のTransform。動かしていなければ無い。
    pub(super) fn 動かした先(&self) -> Option<選んでいる配置情報のTransform> {
        (self.今 != self.元).then(|| self.今.clone())
    }
}
