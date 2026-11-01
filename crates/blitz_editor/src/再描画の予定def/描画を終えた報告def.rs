//! 描画を終えた報告: 1回の描画の後に、再描画の予定へ渡す、描画の終わり方と、描いた後の開いているシーンビューの収束を待つ期限の組。
//! 編集中の描画(シーンビューを描いた描画とUIだけを描いた描画)と再生中の描画(ゲームの1フレームの描画報告)が、同じ値で再描画の予定へ渡すために置く。

use std::time::Instant;

use blitz_design::{MValueObject, M不変Data};

use super::描画の終わり方;

/// 描画を終えた報告とは、1回の描画の終わり方と、描いた後の開いているシーンビューの収束を待つ期限(無ければ無い)の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct 描画を終えた報告 {
    終わり方: 描画の終わり方,
    収束を待つ期限: Option<Instant>, // UIだけを描いた描画は、見えているシーンビューが無いため無い
}
impl M不変Data for 描画を終えた報告 {}
impl MValueObject for 描画を終えた報告 {}

impl 描画を終えた報告 {
    /// 描画の終わり方と収束を待つ期限から作る。
    pub(crate) fn from終わり方と収束を待つ期限(終わり方: 描画の終わり方, 収束を待つ期限: Option<Instant>) -> Self {
        Self { 終わり方, 収束を待つ期限 }
    }

    /// 描画の終わり方。
    pub(crate) fn 終わり方(&self) -> 描画の終わり方 {
        self.終わり方
    }

    /// 描いた後の開いているシーンビューの収束を待つ期限。UIだけを描いたときは無い。
    pub(crate) fn 収束を待つ期限(&self) -> Option<Instant> {
        self.収束を待つ期限
    }
}
