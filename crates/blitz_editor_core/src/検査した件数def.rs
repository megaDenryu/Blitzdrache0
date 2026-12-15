//! 検査が見た項目の件数。検査の結果が指摘と一緒に返すのは、読み手が「指摘が0件」を「何も検査しなかった」と取り違えないためである。

use blitz_design::{MValueObject, M不変Data};

/// 検査した件数とは、検査が見た項目(格子点・道路点など、数え方は道具が決める)の件数のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 検査した件数 {
    件数: usize,
}

impl M不変Data for 検査した件数 {}
impl MValueObject for 検査した件数 {}

impl 検査した件数 {
    /// 件数を包む。
    pub fn from件数(件数: usize) -> Self {
        Self { 件数 }
    }

    /// 件数の値。
    pub fn 値(&self) -> usize {
        self.件数
    }
}
