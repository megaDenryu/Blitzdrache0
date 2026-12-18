//! @explain 計測が標本を入れる配列を、先に確保する標本の本数。描画機会の数が決まった実行は、ウォームアップの後に貯める本数を渡す。無期限実行は0本であり、配列は貯めながら伸びる。
//! 整数へ戻すのは、配列を確保する境界で使う`to本数`だけである。

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct 先に確保する標本の本数 {
    本数: usize,
}

impl 先に確保する標本の本数 {
    pub fn new(本数: usize) -> Self {
        Self { 本数 }
    }

    /// @explain 配列を確保する境界へ渡す整数へ戻す。
    pub fn to本数(self) -> usize {
        self.本数
    }
}
