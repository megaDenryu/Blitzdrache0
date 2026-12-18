//! @explain 行の中の横の区間: 画素の1行の中の、横の位置の閉じた区間。ブラシの軌跡の線分が行の中で測る画素の列を、半径と足の位置で絞るときに使う。

use std::ops::Range;

use blitz_design::{MValueObject, M不変Data};

use super::画素の範囲;

// @explain @contract @purpose 行の中の横の区間とは、画素の1行の中の、画素で数えた横の位置の閉じた区間 [始め, 終わり] のことである。始めは終わり以下である。空の区間はこの型では表さず、生成する関数と重なりを探す関数は `None` を返す。
// 端は無限大でもよい。線分の足の位置で行を切った側は、半直線になることがあるためである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct 行の中の横の区間 {
    始め: f32,
    終わり: f32,
}

impl M不変Data for 行の中の横の区間 {}
impl MValueObject for 行の中の横の区間 {}

impl 行の中の横の区間 {
    // @explain 行の全体。どちらの端も無限大である。
    pub(super) const 全体: Self = Self {
        始め: f32::NEG_INFINITY,
        終わり: f32::INFINITY,
    };

    // @explain 始めと終わりから作る。始めが終わりより大きいか、どちらかが非数なら、空の区間になるため `None` を返す。
    pub(super) fn from始めと終わり(始め: f32, 終わり: f32) -> Option<Self> {
        (始め <= 終わり).then_some(Self { 始め, 終わり })
    }

    // @explain 相手の区間と重なる部分を返す。重ならなければ `None` を返す。
    pub(super) fn find重なる部分(self, 相手: Self) -> Option<Self> {
        Self::from始めと終わり(self.始め.max(相手.始め), self.終わり.min(相手.終わり))
    }

    // @explain 自分と相手の区間を合わせた範囲を、間の隙間も含めて囲む区間を計算する。
    #[must_use]
    pub(super) fn calc相手と合わせて囲む区間(self, 相手: Self) -> Self {
        Self {
            始め: self.始め.min(相手.始め),
            終わり: self.終わり.max(相手.終わり),
        }
    }

    // @explain @purpose この区間に中心が入りうる画素の列の番号の範囲を、0以上 `幅` 未満に収めて計算する。浮動小数の丸めで漏らさないように、少し広く囲む。
    pub(super) fn calc中心が入る列の範囲(self, 幅: u16) -> Range<u16> {
        画素の範囲::calc中心が入る番号の範囲(self.始め..self.終わり, 幅)
    }
}
