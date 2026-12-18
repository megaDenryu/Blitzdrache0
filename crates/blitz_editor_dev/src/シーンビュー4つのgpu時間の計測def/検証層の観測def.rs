//! @explain @contract 検証層の観測: 計測したビルドの検証層の有無と、実行中に検証層が出した指摘の件数の組。合否はこの組から1回だけ決める。

use blitz_design::{MValueObject, M不変Data};

use super::検証層の有無def::検証層の有無;

/// @explain 検証層の観測とは、計測したビルドの検証層の有無と、検証層が出した指摘の件数の組のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 検証層の観測 {
    有無: 検証層の有無,
    指摘件数: u64,
}

impl M不変Data for 検証層の観測 {}
impl MValueObject for 検証層の観測 {}

impl 検証層の観測 {
    pub(super) fn from有無と指摘件数(有無: 検証層の有無, 指摘件数: u64) -> Self {
        Self { 有無, 指摘件数 }
    }

    pub(super) fn 有無(&self) -> 検証層の有無 {
        self.有無
    }

    pub(super) fn 指摘件数(&self) -> u64 {
        self.指摘件数
    }
}
