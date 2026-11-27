//! ギズモのドラッグ: ギズモの取っ手をつかんでから放すまでの、つかんだシーンビューの番号と、操作開始状態と、つかんだ時点のTransformと、動かした今のTransformの組。
//! 動かした今のTransformは、毎回つかんだ時点のTransformへつかんでからの操作量を当てて求める。操作量を積み重ねないため、Esc で元へ戻せ、丸めが溜まらない。
//! 参照: `_doc/設計/ネイティブ版エディター基盤.md`「配置情報の約束」の「ギズモ」の5・6。

use blitz_chunk_editing_core::{世界のファイル, 世界のファイルCommand, 選んでいる配置情報のTransform, 配置情報のコマンドの生成Error};
use blitz_chunk_editing_view::ギズモで操作できる選んでいる配置情報のTransform;
use blitz_editor_view::{ギズモの取っ手, ギズモの図形, ギズモの操作開始状態, シーンビューの番号, 視線の光線};

/// ギズモのドラッグとは、つかんだシーンビューの番号と、ギズモの操作開始状態と、つかんだ時点のTransformと、動かした今のTransformの組のことである。
pub(crate) struct ギズモのドラッグ {
    シーンビューの番号: シーンビューの番号,
    操作開始状態: ギズモの操作開始状態,
    元: 選んでいる配置情報のTransform,
    今: 選んでいる配置情報のTransform,
}

impl ギズモのドラッグ {
    /// つかんだシーンビューと取っ手と、その時点の図形とつかんだときの光線とTransformから作る。つかんだときの光線が軸の直線か輪の面と平行に近く、操作開始状態の基準が決まらなければ無い。
    pub(crate) fn fromつかんだ取っ手と光線(
        シーンビューの番号: シーンビューの番号, 取っ手: ギズモの取っ手, 図形: &ギズモの図形, つかんだときの光線: &視線の光線, transform: 選んでいる配置情報のTransform
    ) -> Option<Self> {
        Some(Self {
            シーンビューの番号,
            操作開始状態: ギズモの操作開始状態::fromつかんだ取っ手と図形と光線(取っ手, 図形, つかんだときの光線)?,
            今: transform.clone(),
            元: transform,
        })
    }

    /// つかんだシーンビューの番号。
    pub(super) fn シーンビューの番号(&self) -> シーンビューの番号 {
        self.シーンビューの番号
    }

    /// つかんでいる取っ手。
    pub(super) fn つかんでいる取っ手(&self) -> ギズモの取っ手 {
        self.操作開始状態.取っ手()
    }

    /// 動かした今のTransform。
    pub(super) fn 今のtransform(&self) -> &選んでいる配置情報のTransform {
        &self.今
    }

    /// 動かした今のTransformを置き換えたドラッグ。
    pub(crate) fn with今のtransform(self, 今: 選んでいる配置情報のTransform) -> Self {
        Self { 今, ..self }
    }

    /// 今のカーソルの光線へ、つかんだ時点のTransformから操作量を当てて求めた動かした先。操作量が決まらないか、型が取っ手を持たなければ無い。
    pub(crate) fn calc動かした先(&self, 光線: &視線の光線) -> Option<選んでいる配置情報のTransform> {
        self.元.applyギズモの操作量(&self.操作開始状態.calc操作量(光線)?)
    }

    // つかんだ時点から動かしていれば、今のTransformへ置き換えるコマンドを1つ作る。動かしていなければ無く、作れなければ配置情報の型付きエラーを返す。
    pub(crate) fn try_into置き換えるコマンド(self, ファイル: &世界のファイル) -> Result<Option<世界のファイルCommand>, 配置情報のコマンドの生成Error> {
        if self.今 == self.元 {
            return Ok(None);
        }
        self.今.try_transformを置き換えるコマンドを作る(ファイル).map(Some)
    }
}
