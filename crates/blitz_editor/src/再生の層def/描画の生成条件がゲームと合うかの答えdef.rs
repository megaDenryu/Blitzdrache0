//! 描画の生成条件がゲームと合うかの答えResult: 再生を始める前の手順の2つ目(エディターのレンダラーの生成条件が、ゲームの生成条件と合うかの比べ)の結果。
use blitz_design::{MResult, MValueObject, M不変Data};

/// 描画の生成条件がゲームと合うかの答えResultとは、エディターのレンダラーの生成条件が、再生するゲームの生成条件と合うか合わないかのことである。合わないとき、手順は再生を始めずにやめ、2つの生成条件の全文はログへ書く(設計の3.7)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 描画の生成条件がゲームと合うかの答えResult {
    /// 合う。
    合う,
    /// 合わない。
    合わない,
}
impl M不変Data for 描画の生成条件がゲームと合うかの答えResult {}
impl MValueObject for 描画の生成条件がゲームと合うかの答えResult {}
impl MResult for 描画の生成条件がゲームと合うかの答えResult {}
