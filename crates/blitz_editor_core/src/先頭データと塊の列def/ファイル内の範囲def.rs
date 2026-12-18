//! @explain ファイル内の先頭と終わりの位置を持ち、指定した位置と長さが範囲に収まるかを調べる。

use blitz_design::{MValueObject, M不変Data};

// @proof ファイル内の範囲とは、先頭から終わりの直前までのバイトの位置のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct ファイル内の範囲 {
    先頭: u64,
    終わり: u64,
}

impl M不変Data for ファイル内の範囲 {}
impl MValueObject for ファイル内の範囲 {}

impl ファイル内の範囲 {
    pub(super) fn from先頭と終わり(先頭: u64, 終わり: u64) -> Option<Self> {
        (先頭 <= 終わり).then_some(Self { 先頭, 終わり })
    }

    pub(super) fn fromファイルの長さ(ファイルの長さ: u64) -> Self {
        Self { 先頭: 0, 終わり: ファイルの長さ }
    }

    // @explain 先頭から長さだけ続く範囲。終わりの位置が u64 に収まらなければ u64 の上限で止める。
    pub(super) fn from先頭と長さ(先頭: u64, 長さ: u64) -> Self {
        Self {
            先頭, 終わり: 先頭.saturating_add(長さ)
        }
    }

    pub(super) fn with先頭から指定した長さまでの範囲(self, 長さ: u64) -> Self {
        Self {
            先頭: self.先頭,
            終わり: self.先頭 + 長さ.min(self.長さ()),
        }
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

    pub(super) fn calc範囲内の終了位置(self, 先頭: u64, 長さ: u64) -> Option<u64> {
        先頭.checked_add(長さ).filter(|終わり| self.先頭 <= 先頭 && *終わり <= self.終わり)
    }

    pub(super) fn 部分範囲を切り出す(self, 先頭: u64, 長さ: u64) -> Option<Self> {
        let 終わり = self.calc範囲内の終了位置(先頭, 長さ)?;
        Some(Self { 先頭, 終わり })
    }
}
