//! パネルの番号: 入力を受けるパネル1つを見分ける値。シーンビューは何枚でも開けるため番号で見分け、見下ろし図は1つしか開けないため種類だけで見分ける(説明書「2.1 区画」)。
//! 押し始めたパネルと操作中のパネルを、エディターがこの値で持つ。今の区画ではシーンビューは1枚だけである。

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

/// パネルの番号とは、入力を受けるパネルが、番号で見分けるシーンビューか、見下ろし図かのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(in super::super) enum パネルの番号 {
    シーンビュー(シーンビューの番号),
    見下ろし図,
}

impl M不変Data for パネルの番号 {}
impl MValueObject for パネルの番号 {}
