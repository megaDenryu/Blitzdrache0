//! @proof @explain 表の区画: 書き出しが節を頁に分けるときの、頁に分ける節のうち、続いた状態の列と続いた行が作る長方形。列と行は、節の列と行の中の位置の範囲で持つ。
//! 頁の候補から最後の列か行を除いた区画と、候補を頁にした後に区画に残る右と下の区画を作る。どの区画も列と行を1つ以上持つ(空の残りは作らず None を返す)。
//! 頁を切り出すのは、節の側(`頁に分ける節::try_区画を切り出す`)である。区画は、どの節の区画かを持たないため、切り出す節が範囲内かを検査する。

use std::ops::Range;

use blitz_design::{MValueObject, M不変Data};

use super::頁に分ける節def::頁に分ける節;
use crate::見本の行::見本の状態;

/// @proof 表の区画とは、頁に分ける節のうち、続いた状態の列と続いた行が作る長方形を、節の列と行の中の位置の範囲で表したもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 表の区画 {
    列: Range<usize>, // 全部の状態の列の中の位置
    行: Range<usize>, // 節の行の中の位置
}
impl M不変Data for 表の区画 {}
impl MValueObject for 表の区画 {}

impl 表の区画 {
    pub(super) fn from頁に分ける節(節: &頁に分ける節) -> Self {
        Self {
            列: 0..見本の状態::全部.len(),
            行: 0..節.行の数(),
        }
    }

    /// @proof 全部の状態の列の中の、この区画の列の位置の範囲。
    pub(super) const fn 列の範囲(&self) -> &Range<usize> {
        &self.列
    }

    /// @proof 節の行の中の、この区画の行の位置の範囲。
    pub(super) const fn 行の範囲(&self) -> &Range<usize> {
        &self.行
    }

    /// @explain 最後の列を除いた区画。列が1つなら除けないので None を返す。
    pub(super) fn 最後の列を除いた区画(&self) -> Option<Self> {
        (self.列.len() > 1).then(|| Self {
            列: self.列.start..self.列.end.saturating_sub(1),
            行: self.行.clone(),
        })
    }

    /// @explain 最後の行を除いた区画。行が1つなら除けないので None を返す。
    pub(super) fn 最後の行を除いた区画(&self) -> Option<Self> {
        (self.行.len() > 1).then(|| Self {
            列: self.列.clone(),
            行: self.行.start..self.行.end.saturating_sub(1),
        })
    }

    /// @explain この区画から、左上を合わせて頁にした区画を除いた残りのうち、頁の右(頁と同じ行の、頁より後ろの列)の区画。残りが無ければ None を返す。
    pub(super) fn 右の残りの区画(&self, 頁にした区画: &Self) -> Option<Self> {
        let 残り = Self {
            列: 頁にした区画.列.end..self.列.end,
            行: 頁にした区画.行.clone(),
        };
        (!残り.列.is_empty()).then_some(残り)
    }

    /// @explain この区画から、左上を合わせて頁にした区画を除いた残りのうち、頁の下(頁より後ろの行の、この区画の全部の列)の区画。残りが無ければ None を返す。
    pub(super) fn 下の残りの区画(&self, 頁にした区画: &Self) -> Option<Self> {
        let 残り = Self {
            列: self.列.clone(),
            行: 頁にした区画.行.end..self.行.end,
        };
        (!残り.行.is_empty()).then_some(残り)
    }
}
