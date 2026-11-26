//! ファイル内の先頭と終わりの位置を持ち、指定した位置と長さが範囲に収まるかを調べる。

use blitz_design::{MValueObject, M不変Data};

// ファイル内の範囲とは、先頭から終わりの直前までのバイトの位置のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ファイル内の範囲 {
    先頭: u64,
    終わり: u64,
}

impl M不変Data for ファイル内の範囲 {}
impl MValueObject for ファイル内の範囲 {}

impl ファイル内の範囲 {
    pub(super) fn try_from先頭と終わり(先頭: u64, 終わり: u64) -> Option<Self> {
        (先頭 <= 終わり).then_some(Self { 先頭, 終わり })
    }

    pub(super) fn fromファイルの長さ(終わり: u64) -> Self {
        Self { 先頭: 0, 終わり }
    }

    pub(super) fn 先頭(self) -> u64 {
        self.先頭
    }

    pub(super) fn 終わり(self) -> u64 {
        self.終わり
    }

    pub(super) fn 長さ(self) -> u64 {
        self.終わり - self.先頭
    }

    pub(super) fn try_calc範囲内の終わり(self, 先頭: u64, 長さ: u64) -> Option<u64> {
        先頭.checked_add(長さ).filter(|終わり| self.先頭 <= 先頭 && *終わり <= self.終わり)
    }

    pub(super) fn try_部分範囲(self, 先頭: u64, 長さ: u64) -> Option<Self> {
        let 終わり = self.try_calc範囲内の終わり(先頭, 長さ)?;
        Some(Self { 先頭, 終わり })
    }
}
