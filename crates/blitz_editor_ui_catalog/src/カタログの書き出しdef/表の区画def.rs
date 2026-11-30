//! 表の区画: 書き出しが節を頁に分けるときの、節の全体のうち、続いた状態の列と続いた行が作る長方形。列と行は、節の全体の列と行の中の位置の範囲で持つ。
//! 頁の候補から最後の列か行を除く操作と、候補を頁にした後に区画に残る右と下の区画を作る操作を持つ。どの区画も列と行を1つ以上持つ(空の残りは作らず None を返す)。

use std::ops::Range;

use blitz_design::{MValueObject, M不変Data};

use crate::表の見せ方def::表の頁;

/// 表の区画とは、節の全体のうち、続いた状態の列と続いた行が作る長方形を、節の全体の列と行の中の位置の範囲で表したもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct 表の区画 {
    列: Range<usize>, // 節の全体の状態の列の中の位置
    行: Range<usize>, // 節の全体の行の中の位置
}
impl M不変Data for 表の区画 {}
impl MValueObject for 表の区画 {}

impl 表の区画 {
    /// 節の全体の、全部の列と全部の行の区画。
    pub(super) fn from節の全体(節の全体: &表の頁) -> Self {
        Self { 列: 0..節の全体.列list().len(), 行: 0..節の全体.行list().len() }
    }

    /// 節の全体から、この区画の列と行を切り出した頁。
    pub(super) fn to表の頁(&self, 節の全体: &表の頁) -> 表の頁 {
        let 列list = 節の全体.列list().iter().skip(self.列.start).take(self.列.len()).copied().collect();
        let 行list = 節の全体.行list().iter().skip(self.行.start).take(self.行.len()).copied().collect();
        表の頁::from節の見出しと列と行(節の全体.節の見出し(), 列list, 行list)
    }

    /// 最後の列を除いた区画。列が1つなら除けないので None を返す。
    pub(super) fn with最後の列を除く(&self) -> Option<Self> {
        (self.列.len() > 1).then(|| Self { 列: self.列.start..self.列.end.saturating_sub(1), 行: self.行.clone() })
    }

    /// 最後の行を除いた区画。行が1つなら除けないので None を返す。
    pub(super) fn with最後の行を除く(&self) -> Option<Self> {
        (self.行.len() > 1).then(|| Self { 列: self.列.clone(), 行: self.行.start..self.行.end.saturating_sub(1) })
    }

    /// この区画から、左上を合わせて頁にした区画を除いた残りのうち、頁の右(頁と同じ行の、頁より後ろの列)の区画。残りが無ければ None を返す。
    pub(super) fn 右の残り(&self, 頁にした区画: &Self) -> Option<Self> {
        let 残り = Self { 列: 頁にした区画.列.end..self.列.end, 行: 頁にした区画.行.clone() };
        (!残り.列.is_empty()).then_some(残り)
    }

    /// この区画から、左上を合わせて頁にした区画を除いた残りのうち、頁の下(頁より後ろの行の、この区画の全部の列)の区画。残りが無ければ None を返す。
    pub(super) fn 下の残り(&self, 頁にした区画: &Self) -> Option<Self> {
        let 残り = Self { 列: self.列.clone(), 行: 頁にした区画.行.end..self.行.end };
        (!残り.行.is_empty()).then_some(残り)
    }
}
