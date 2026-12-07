//! 行の中から読み取った節の参照1件。節名と、その参照を読み取った箇所の行内のバイト範囲を持つ。
//! 読み取る側だけが参照の形(`Xの節`・`「X」`・`『X』`)を知り、違反の本文を作る側は範囲だけを使う。

use std::ops::Range;

pub struct 読み取った節の参照 {
    節名: String,
    行内のバイト範囲: Range<usize>,
}

impl 読み取った節の参照 {
    pub fn from節名と行内のバイト範囲(節名: String, 行内のバイト範囲: Range<usize>) -> Self {
        Self { 節名, 行内のバイト範囲 }
    }

    pub fn 節名(&self) -> &str {
        &self.節名
    }

    pub fn 行内のバイト範囲(&self) -> Range<usize> {
        self.行内のバイト範囲.clone()
    }
}
