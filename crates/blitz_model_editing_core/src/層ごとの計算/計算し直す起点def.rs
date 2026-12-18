//! @explain 計算し直す起点: 積み重ねを書き換えたときに、どの層から上の結果を作り直すか。

use blitz_design::{MValueObject, M不変Data};

use crate::操作の層の添字;

/// @explain 計算し直す起点とは、積み重ねの書き換えが変えた一番下の層のことである。その層から上の結果は作り直し、下の層の結果はそのまま使う。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 計算し直す起点 {
    /// @explain 元の形の層から。全部の層の結果を作り直す。
    元の形の層から,
    /// @explain 操作の層の列の指した添字の層から。元の形の層と、それより下の操作の層の結果はそのまま使う。
    操作の層から(操作の層の添字),
}

impl M不変Data for 計算し直す起点 {}
impl MValueObject for 計算し直す起点 {}

impl 計算し直す起点 {
    // @explain そのまま使う結果の数。結果の列は、元の形の層の結果を先頭に、操作の層の結果を下から順に並べたものである。
    pub(crate) fn そのまま使う結果の数(&self) -> usize {
        match self {
            Self::元の形の層から => 0,
            Self::操作の層から(添字) => 添字.添字() + 1,
        }
    }

    // @explain @purpose 2つの起点のうち、下にある方。積み重ねの書き換えを続けて当てたときに、一番下の起点から1回だけ計算し直すために使う。後の書き換えは前の書き換えの後の積み重ねを指すが、どちらの起点より下の層も変わらないので、下にある方から計算し直せば足りる。
    #[must_use]
    pub(crate) fn calc下にある方の起点(self, 他: Self) -> Self {
        if 他.そのまま使う結果の数() < self.そのまま使う結果の数() { 他 } else { self }
    }
}
