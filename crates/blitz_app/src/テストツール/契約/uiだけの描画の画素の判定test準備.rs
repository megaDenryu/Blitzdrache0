//! @explain UIだけの描画の画素の判定のテストが、読み戻した提示画像の代わりに判定へ渡す、GPUを使わずに組む正方形の提示画像。

#![allow(clippy::unwrap_used)]

use blitz_render::{提示の寸法, 提示画像の中の物理画素の位置};

use crate::smoke::シーンの矩形の画素の判定::画素を読める提示画像;

/// @explain 行優先で画素を並べた正方形のテスト用の提示画像。
pub(super) struct テスト用の提示画像 {
    一辺: u32,
    画素列: Vec<[u8; 4]>,
}

impl テスト用の提示画像 {
    pub(super) fn 黒で作る() -> Self {
        Self::一辺を決めて黒で作る(8)
    }

    pub(super) fn 一辺を決めて黒で作る(一辺: u32) -> Self {
        Self {
            一辺,
            画素列: vec![[0, 0, 0, 255]; usize::try_from(一辺 * 一辺).unwrap()],
        }
    }

    pub(super) fn 画素を置く(mut self, 位置: 提示画像の中の物理画素の位置) -> Self {
        let 添字 = usize::try_from(位置.縦() * self.一辺 + 位置.横()).unwrap();
        self.画素列[添字] = [10, 20, 30, 255];
        self
    }

    pub(super) fn 範囲を塗る(self, 横の範囲: std::ops::Range<u32>, 縦の範囲: std::ops::Range<u32>) -> Self {
        縦の範囲
            .flat_map(|縦| 横の範囲.clone().map(move |横| (横, 縦)))
            .fold(self, |画像, (横, 縦)| 画像.画素を置く(左上の角().横の位置を置き換える(横).縦の位置を置き換える(縦)))
    }
}

impl 画素を読める提示画像 for テスト用の提示画像 {
    fn 寸法(&self) -> 提示の寸法 {
        提示の寸法::一画素四方().幅を置き換える(self.一辺).高さを置き換える(self.一辺)
    }

    fn 画素(&self, 位置: 提示画像の中の物理画素の位置) -> Option<[u8; 4]> {
        if 位置.横() >= self.一辺 || 位置.縦() >= self.一辺 {
            return None;
        }
        self.画素列.get(usize::try_from(位置.縦() * self.一辺 + 位置.横()).unwrap()).copied()
    }
}

pub(super) fn 左上の角() -> 提示画像の中の物理画素の位置 {
    提示画像の中の物理画素の位置::左上の角()
}
