//! 計測が標本を入れる並びを、先に確保する標本の本数。描画機会の数が決まった実行は、ウォームアップの後に貯める本数を渡す。無期限実行は0本であり、並びは貯めながら伸びる。
//! 整数へ戻すのは、並びを確保する境界で使う`to本数`だけである。

/// 標本を入れる並びを先に確保する標本の本数。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct 先に確保する標本の本数 {
    本数: usize,
}

impl 先に確保する標本の本数 {
    pub fn new(本数: usize) -> Self {
        Self { 本数 }
    }

    pub fn to本数(self) -> usize {
        self.本数
    }
}
