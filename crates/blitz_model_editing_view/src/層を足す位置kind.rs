//! @explain 層を足す位置Kind: 層を足すとき、新しい層を入れる位置を、選んでいる層から決めた種類の区別。
//! 種類の決め方は、層を足す位置(`層を足す位置::fromパネルとファイル`)だけが持つ。

use blitz_design::{MValueObject, M不変Data};

use crate::層の番号def::層の番号;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 層を足す位置Kind {
    /// @explain 何も選んでいない。操作の層の列の一番上へ足す。
    一番上,
    /// @explain 元の形の層を選んでいる。操作の層の列の先頭(元の形の層の真上)へ足す。
    元の形の真上,
    /// @explain 操作の層を選んでいる。その層の真上へ足す。
    選んでいる層の真上 {
        番号: 層の番号,
    },
}

impl M不変Data for 層を足す位置Kind {}
impl MValueObject for 層を足す位置Kind {}
