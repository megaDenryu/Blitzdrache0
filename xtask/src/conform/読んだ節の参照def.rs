//! 行の中から読んだ節の参照1件。節名と、その参照を読んだ箇所の行の中のバイトの範囲を持つ。
//! 読み取る側だけが参照の形(`Xの節`・`「X」`・`『X』`)を知り、違反の本文を作る側は範囲だけを使う。

use std::ops::Range;

pub struct 読んだ節の参照 {
    節名: String,
    行の中の範囲: Range<usize>,
}

impl 読んだ節の参照 {
    pub fn new(節名: String, 行の中の範囲: Range<usize>) -> Self {
        Self { 節名, 行の中の範囲 }
    }

    pub fn 節名(&self) -> &str {
        &self.節名
    }

    pub fn 行の中の範囲(&self) -> Range<usize> {
        self.行の中の範囲.clone()
    }
}
