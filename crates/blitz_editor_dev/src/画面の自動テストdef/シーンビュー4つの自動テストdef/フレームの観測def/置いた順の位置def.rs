//! @explain @contract @coupled 置いた順の位置: シーンビュー4つのフレームの観測結果が、開いているシーンビューを、そのフレームの描画入力に置いた順で区別するために持つ値。
//! 置いた順の位置は、フレームの描画の報告のシーンビューごとの結末の列の添字と同じ数である。

use blitz_design::{MValueObject, M不変Data};

/// @explain @contract 置いた順の位置とは、シーンビューを置いた描画入力の中の位置(0起点)のことである。フレームの描画の報告のシーンビューごとの結末の列の添字と同じ数であり、置いたシーンビューを置いた順に並べ、先頭を参照する鍵である。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 置いた順の位置(usize);

impl M不変Data for 置いた順の位置 {}
impl MValueObject for 置いた順の位置 {}

impl 置いた順の位置 {
    pub(crate) fn new(位置: usize) -> Self {
        Self(位置)
    }

    pub(crate) fn 先頭() -> Self {
        Self(0)
    }
}
