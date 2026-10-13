//! パネルの番号: 開いているパネル1つを見分ける値。シーンビューは何枚でも開けるため番号で見分け、見下ろし図・インスペクター・棚は1つしか開けないため種類だけで見分ける(説明書「2.1 区画」)。
//! 押し始めたパネルと操作中のパネルを、エディターがこの値で持つ。今の区画ではシーンビューは1枚だけである。
//! パネルの種類は、操作中のパネル(キーとメニューの操作が効くパネル)になれるかの性質を持つ。なれるのはシーンビューと見下ろし図だけである(説明書「2.10 操作中のパネル」)。パネルの種類を足す実装者は、この列挙へ選択肢を1つ足し、なれるかを答える。

use blitz_design::{MValueObject, M不変Data};

/// シーンビューの番号とは、開いているシーンビューを開いた順に0から数えた番号のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub(in super::super) struct シーンビューの番号 {
    番号: u32,
}

impl M不変Data for シーンビューの番号 {}
impl MValueObject for シーンビューの番号 {}

impl シーンビューの番号 {
    /// 起動したときに開く、最初のシーンビューの番号。
    pub(in super::super) const 最初の: Self = Self { 番号: 0 };
}

/// パネルの番号とは、開いているパネルが、番号で見分けるシーンビューか、種類で見分ける見下ろし図・インスペクター・棚かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(in super::super) enum パネルの番号 {
    シーンビュー(シーンビューの番号),
    見下ろし図,
    インスペクター,
    棚,
}

impl M不変Data for パネルの番号 {}
impl MValueObject for パネルの番号 {}

impl パネルの番号 {
    /// このパネルの種類が、操作中のパネルになれるか。インスペクターと棚は、押しても操作中のパネルにならず、最後に押したパネルも変えない(説明書「2.5 キーが効くとき」「2.10 操作中のパネル」)。
    pub(in super::super) fn 操作中のパネルになれるか(self) -> bool {
        match self {
            Self::シーンビュー(_) | Self::見下ろし図 => true,
            Self::インスペクター | Self::棚 => false,
        }
    }

    /// シーンビューならその番号。ほかの種類なら無い。
    pub(in super::super) fn シーンビューの番号(self) -> Option<シーンビューの番号> {
        match self {
            Self::シーンビュー(番号) => Some(番号),
            Self::見下ろし図 | Self::インスペクター | Self::棚 => None,
        }
    }
}
