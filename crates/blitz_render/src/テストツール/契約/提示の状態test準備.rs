//! 提示の状態と要求寸法への追従の回帰テストが共有する準備。ウィンドウ寸法の通知と、寸法を持つ提示の状態を数値から短く組み立てる。

#![allow(clippy::unwrap_used)]

use crate::extent::{ウィンドウ寸法, 非ゼロ寸法};
use crate::renderer::presentation::state::提示状態;

pub(in crate::テストツール) fn 通知(幅: u32, 高さ: u32) -> ウィンドウ寸法 {
    ウィンドウ寸法::new(幅, 高さ)
}

impl 非ゼロ寸法 {
    pub(in crate::テストツール) fn from幅と高さ(幅: u32, 高さ: u32) -> Self {
        Self::fromウィンドウ寸法(通知(幅, 高さ)).unwrap()
    }
}

pub(in crate::テストツール) fn 陳腐化(幅: u32, 高さ: u32) -> 提示状態 {
    提示状態::陳腐化 {
        寸法: 非ゼロ寸法::from幅と高さ(幅, 高さ)
    }
}

pub(in crate::テストツール) fn 描画可能(幅: u32, 高さ: u32) -> 提示状態 {
    提示状態::描画可能 {
        寸法: 非ゼロ寸法::from幅と高さ(幅, 高さ)
    }
}
