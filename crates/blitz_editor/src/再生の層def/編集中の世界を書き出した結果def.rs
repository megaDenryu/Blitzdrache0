//! 編集中の世界を書き出した結果Result: 再生を始める前の手順の4つ目(編集中の世界を書き出す)の結果。
use blitz_design::{MResult, MValueObject, M不変Data};

/// 編集中の世界を書き出した結果Resultとは、再生を始める前の手順の4つ目が、続けてよいか、書き出せずにやめるかのことである。やめるとき、お知らせの帯と誤りの全文は、再生の層が出し済みである(説明書「11.9」)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 編集中の世界を書き出した結果Result {
    /// 続ける。編集中の世界を書き出して焼いたか、書き出さずにゲームが持つ世界を遊ぶと決めた。どちらも、準備に遊ぶ世界の出どころを置いた。
    続ける,
    /// やめる。編集中の世界を書き出せなかった。手順は、残りの手順を行わずに再生を始めない。
    やめる,
}
impl M不変Data for 編集中の世界を書き出した結果Result {}
impl MValueObject for 編集中の世界を書き出した結果Result {}
impl MResult for 編集中の世界を書き出した結果Result {}
