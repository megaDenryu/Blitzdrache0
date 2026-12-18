//! @explain ギズモの取っ手の画素: 表示中のギズモの、座標軸ごとの取っ手をつかめる点の、メインのウインドウの提示画像の中の位置。台本の「ギズモの取っ手を指す」が、カーソルをこの位置へ動かす。

use blitz_design::{M不変Data, M観測結果};
use blitz_editor_core::座標軸;
use blitz_render::提示画像の中の物理画素の位置;

/// @explain ギズモの取っ手の画素とは、座標軸1つの取っ手をつかめる点の、提示画像の中の物理画素の位置のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ギズモの取っ手の画素 {
    軸: 座標軸,
    位置: 提示画像の中の物理画素の位置,
}

impl M不変Data for ギズモの取っ手の画素 {}
impl M観測結果 for ギズモの取っ手の画素 {}

impl ギズモの取っ手の画素 {
    pub fn new(軸: 座標軸, 位置: 提示画像の中の物理画素の位置) -> Self {
        Self { 軸, 位置 }
    }

    pub fn 軸(&self) -> 座標軸 {
        self.軸
    }

    pub fn 位置(&self) -> 提示画像の中の物理画素の位置 {
        self.位置
    }
}
