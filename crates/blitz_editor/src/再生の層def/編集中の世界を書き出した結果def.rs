//! @explain 編集中の世界の書き出しResult: 再生を始める前の手順の4つ目(編集中の世界を書き出す)の結果。
use blitz_design::{MResult, MValueObject, M不変Data};

use super::遊ぶ世界の出どころ;

/// @explain @contract 編集中の世界の書き出しResultとは、再生を始める前の手順の4つ目が、続けてよい(遊ぶ世界の出どころを答える)か、書き出せずにやめるかのことである。続けるなら出どころを持つため、続けると答えたのに出どころを置かない実装を型が許さない。やめるとき、お知らせ欄とエラーの全文は、再生の層が出し済みである(説明書「11.9」)。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 編集中の世界の書き出しResult {
    /// @explain 続ける。編集中の世界を書き出して焼いたか、書き出さずにゲームが持つ世界を遊ぶと決めた。どちらも、遊ぶ世界の出どころを持つ。手順が準備へ置く。
    続ける(遊ぶ世界の出どころ),
    /// @explain @contract やめる。編集中の世界を書き出せなかった。手順は、残りの手順を行わずに再生を始めない。
    やめる,
}
impl M不変Data for 編集中の世界の書き出しResult {}
impl MValueObject for 編集中の世界の書き出しResult {}
impl MResult for 編集中の世界の書き出しResult {}
