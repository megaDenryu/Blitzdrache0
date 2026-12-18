//! @explain @contract 行の中から読み取った節の参照1件。節名と、その参照を読み取った箇所の行内のバイト範囲と、読み取った形を持つ。
//! 読み取る側だけが参照の形(`Xの節`・`「X」節`・`下の「X」`など)を知り、判定する側は形の種類と範囲だけを使う。

use std::ops::Range;

use super::参照の形kind::参照の形Kind;

pub struct 読み取った節の参照 {
    節名: String,
    行内のバイト範囲: Range<usize>,
    参照の形: 参照の形Kind,
}

impl 読み取った節の参照 {
    pub fn from節名とバイト範囲と形(節名: String, 行内のバイト範囲: Range<usize>, 参照の形: 参照の形Kind) -> Self {
        Self {
            節名, 行内のバイト範囲, 参照の形
        }
    }

    pub fn 節名(&self) -> &str {
        &self.節名
    }

    pub fn 行内のバイト範囲(&self) -> Range<usize> {
        self.行内のバイト範囲.clone()
    }

    pub fn 参照の形(&self) -> 参照の形Kind {
        self.参照の形
    }
}
