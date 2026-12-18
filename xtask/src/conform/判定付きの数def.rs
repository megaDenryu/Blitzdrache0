//! @explain @purpose 判定付きの数とは、ある指標の数と、その数を閾値に当てて決めた判定を組にした値のことである。
//! 型の分量の指標ごとの判定を、表示の `6(B)` の形へ写すために使う。行数の注意も、数えた行数とその判定を組で持つために使う。

use std::fmt;

use super::健康診断の判定def::健康診断の判定;
use super::判定の閾値def::判定の閾値;

#[derive(Debug, Clone, Copy)]
pub struct 判定付きの数 {
    数: usize,
    判定: 健康診断の判定,
}

impl 判定付きの数 {
    pub const fn from閾値と数(閾値: 判定の閾値, 数: usize) -> Self {
        Self { 数, 判定: 閾値.数を判定する(数) }
    }

    pub const fn 数(self) -> usize {
        self.数
    }

    pub const fn 判定(self) -> 健康診断の判定 {
        self.判定
    }
}

impl fmt::Display for 判定付きの数 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}({})", self.数, self.判定.記号())
    }
}
