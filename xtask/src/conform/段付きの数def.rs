//! 段付きの数とは、ある指標の数と、その数を閾値に当てて決めた段を組にした値のことである。
//! 型の分量の指標ごとの段を、表示の `6(B)` の形へ写すために使う。

use std::fmt;

use super::判定の段def::判定の段;
use super::段の閾値def::段の閾値;

#[derive(Debug, Clone, Copy)]
pub struct 段付きの数 {
    数: usize,
    段: 判定の段,
}

impl 段付きの数 {
    pub const fn new(閾値: 段の閾値, 数: usize) -> Self {
        Self { 数, 段: 閾値.段を決める(数) }
    }

    pub const fn 段(self) -> 判定の段 {
        self.段
    }
}

impl fmt::Display for 段付きの数 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}({})", self.数, self.段.記号())
    }
}
