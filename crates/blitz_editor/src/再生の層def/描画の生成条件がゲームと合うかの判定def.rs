//! @explain @see 描画の生成条件がゲームと合うかの判定Result: 再生を始める前の手順の2つ目(エディターのレンダラーの生成条件が、ゲームの生成条件と合うかの比べ)の結果。
use blitz_design::{MResult, MValueObject, M不変Data};

/// @explain @see 描画の生成条件がゲームと合うかの判定Resultとは、エディターのレンダラーの生成条件が、再生するゲームの生成条件と合うか、合わないか、ゲームの生成条件を組めなかったかのことである。合わないときと組めなかったとき、手順は再生を始めずに別の文で知らせてやめ、エラーの全文はログへ書く(設計の3.7)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 描画の生成条件がゲームと合うかの判定Result {
    合う,
    合わない,
    /// @explain ゲームの再生の構成値を組めなかった。比べられていない。
    組めなかった,
}
impl M不変Data for 描画の生成条件がゲームと合うかの判定Result {}
impl MValueObject for 描画の生成条件がゲームと合うかの判定Result {}
impl MResult for 描画の生成条件がゲームと合うかの判定Result {}
