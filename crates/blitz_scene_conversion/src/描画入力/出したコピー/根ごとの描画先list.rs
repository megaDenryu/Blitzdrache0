//! @explain @purpose 出したコピーの根の添字ごとに、その根の描く物が描画束の中のどの描画対象のどの個体になったかを持つ。
//! 出したコピーを動かすとき、根を指して、その根の個体を動く個体として宣言するために使う(設計書の決め4)。

use std::ops::Range;

use blitz_engine::根の添字;
use blitz_render::描画対象の添字;

use super::出したコピーの個体の描画先def::出したコピーの個体の描画先;

/// @explain 根ごとの描画先Listとは、出したコピーの根の列と同じ順・同じ長さの、根ごとの個体の描画先の列のことである。描く物を持たない根の描画先は空の列である。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 根ごとの描画先List {
    根ごとの描画先: Vec<Vec<出したコピーの個体の描画先>>, // 位置が根の添字
}

impl 根ごとの描画先List {
    pub(super) fn new(根の数: usize) -> Self {
        Self {
            根ごとの描画先: vec![Vec::new(); 根の数]
        }
    }

    // @explain @purpose @contract 根の描く物を積んだ描画対象の、個体添字の範囲の個体を、その根の描画先へ足す。同じメッシュの描く物を1つの描画対象に集めると、描く物の個体は描画対象の個体の列の途中から始まるので、範囲で受け取る。根の添字が根の列の範囲内にあることは、実行用のプレハブの構築時に確認済みである。
    pub(super) fn 描画対象の個体を足す(&mut self, 根: 根の添字, 描画対象: 描画対象の添字, 個体添字の範囲: Range<usize>) {
        let 描画先list = &mut self.根ごとの描画先[根.添字()];
        描画先list.extend((0_u32..).take(個体添字の範囲.end).skip(個体添字の範囲.start).map(|個体添字| 出したコピーの個体の描画先::new(描画対象, 個体添字)));
    }

    /// @explain 根の個体の描画先の列を探す。根の列の外の添字には `None` を返す。
    pub fn find根の描画先(&self, 根: 根の添字) -> Option<&[出したコピーの個体の描画先]> {
        self.根ごとの描画先.get(根.添字()).map(Vec::as_slice)
    }
}
