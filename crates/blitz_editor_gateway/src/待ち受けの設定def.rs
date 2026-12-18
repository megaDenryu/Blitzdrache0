//! @proof 待ち受けの設定。待ち受け範囲とポートの方式の組。

use crate::{ポートの方式, 待ち受け範囲};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 待ち受けの設定 {
    範囲: 待ち受け範囲,
    ポートの方式: ポートの方式,
}

impl 待ち受けの設定 {
    pub fn new(範囲: 待ち受け範囲, ポートの方式: ポートの方式) -> Self {
        Self { 範囲, ポートの方式 }
    }

    pub fn 範囲(&self) -> 待ち受け範囲 {
        self.範囲
    }

    pub fn ポートの方式(&self) -> ポートの方式 {
        self.ポートの方式
    }
}
