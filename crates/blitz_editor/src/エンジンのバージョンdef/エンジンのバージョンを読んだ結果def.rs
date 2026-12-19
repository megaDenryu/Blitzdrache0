//! @purpose @contract エンジンのバージョンを git から読んだ結果。ランチャーの行の表示と、エディターのお知らせ欄の1行が、この型だけを読む。
//! 読む工程の本体(`try_read`)は U1 が書く。git の呼び方は `_doc/設計/プロジェクトとエンジンのバージョンの設計.md` の「git から読む手順」にある。

use super::{
    gitのコマンド, エンジンのバージョン, エンジンのバージョンのreadError, エンジンの新しさKind, 最新のエンジン
};
use blitz_design::{MResult, MValueObject, M不変Data};

/// @explain 最新を取りに行くかKindとは、読む前に `engine/` で `git fetch` を打つかの区別のことである。ランチャーが背景のスレッドで読むときは取りに行き、エディターが開いたときの1行では取りに行かない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 最新を取りに行くかKind {
    取りに行く,
    手元のまま,
}
impl M不変Data for 最新を取りに行くかKind {}
impl MValueObject for 最新を取りに行くかKind {}

/// @explain 取り出したエンジンKindとは、`engine/` に取り出したコミットが、コミットしたサブモジュールの指す先と同じかの区別のことである。組むのは取り出した方である。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 取り出したエンジンKind {
    指す先と同じ,
    指す先と違う(エンジンのバージョン),
}
impl M不変Data for 取り出したエンジンKind {}
impl MValueObject for 取り出したエンジンKind {}

/// @explain エンジンのバージョンを読んだ結果とは、プロジェクトがコミットしたサブモジュールの指す先のバージョンと、取り出したエンジン・最新・新しさの組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct エンジンのバージョンを読んだ結果 {
    指す先: エンジンのバージョン,
    取り出したエンジン: 取り出したエンジンKind,
    最新: 最新のエンジン,
    新しさ: エンジンの新しさKind,
}
impl M不変Data for エンジンのバージョンを読んだ結果 {}
impl MResult for エンジンのバージョンを読んだ結果 {}

impl エンジンのバージョンを読んだ結果 {
    /// @contract プロジェクトのルートの git と、その下の `engine/` の git を呼んで読む。終わるまで待つので、イベントループのスレッドから呼ばない。
    pub(crate) fn try_read(プロジェクトのルート: &gitのコマンド, 取りに行くか: 最新を取りに行くかKind) -> Result<Self, エンジンのバージョンのreadError> {
        let _ = (プロジェクトのルート, 取りに行くか);
        todo!("U1 が書く: 設計の文書の「git から読む手順」のとおりに読み、エンジンの新しさKind::最新と比べて判定する で新しさを決める")
    }
    pub(crate) fn from読んだ事実(指す先: エンジンのバージョン, 取り出したエンジン: 取り出したエンジンKind, 最新: 最新のエンジン, 最新の祖先か: bool) -> Self {
        let 新しさ = エンジンの新しさKind::最新と比べて判定する(&指す先, &最新, 最新の祖先か);
        Self { 指す先, 取り出したエンジン, 最新, 新しさ }
    }
    pub(crate) fn 指す先(&self) -> &エンジンのバージョン {
        &self.指す先
    }
    pub(crate) fn 取り出したエンジン(&self) -> &取り出したエンジンKind {
        &self.取り出したエンジン
    }
    pub(crate) fn 最新(&self) -> &最新のエンジン {
        &self.最新
    }
    pub(crate) fn 新しさ(&self) -> &エンジンの新しさKind {
        &self.新しさ
    }
}
