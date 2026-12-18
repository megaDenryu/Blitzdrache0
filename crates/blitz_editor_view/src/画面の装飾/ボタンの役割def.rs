//! @explain @contract ボタンの役割: 押すボタンが、画面の中で何の役をする操作かを表す選択肢。色・線の太さ・寸法・置く場所の名前を持たない。見た目は、画面のデザインごとに `画面の描き手の組` が選ぶ。
//! 役割は押す操作の重さであり、選ぶ部品(切り替えと選択肢のボタン)の見た目は `切り替えの描き手` のままにする。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ボタンの役割 {
    /// @explain 主。区画で1つの、画面でいちばん大事な操作。
    主,
    普通,
    /// @explain 控えめ。道具の並びや行の中の小さな操作。
    控えめ,
    /// @explain 危険。消す・捨てるなど、取り返しのつきにくい操作。
    危険,
}

impl M不変Data for ボタンの役割 {}
impl MValueObject for ボタンの役割 {}
