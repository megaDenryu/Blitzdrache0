//! @explain @contract @purpose 行数の計測とは、行数を数える対象のファイル1つについて、パス・数えた行数・数えから除いた Graphite のマクロの本体の行数を組にした値のことである。
//! 数えた行数は、Graphite のマクロの本体を除いた後の数であり、健康診断の判定と経過観察の記録の数が比べるのはこの数である。除いた行数は、原文の行数と食い違う理由を表示で見せるために持つ。

use std::path::{Path, PathBuf};

pub struct 行数の計測 {
    パス: PathBuf,
    数えた行数: usize,
    除いたマクロの本体の行数: usize,
}

impl 行数の計測 {
    pub const fn fromパス(パス: PathBuf) -> Self {
        Self {
            パス,
            数えた行数: 0,
            除いたマクロの本体の行数: 0,
        }
    }

    pub const fn with数えた行数(mut self, 数えた行数: usize) -> Self {
        self.数えた行数 = 数えた行数;
        self
    }

    pub const fn withマクロの本体を除いた行数(mut self, 除いた行数: usize) -> Self {
        self.除いたマクロの本体の行数 = 除いた行数;
        self
    }

    pub fn パス(&self) -> &Path {
        &self.パス
    }

    pub const fn 数えた行数(&self) -> usize {
        self.数えた行数
    }

    pub const fn 除いたマクロの本体の行数(&self) -> usize {
        self.除いたマクロの本体の行数
    }
}
