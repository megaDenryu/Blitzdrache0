//! @explain 布素材の生成のうち、バイト列の長さと布粒子添字の範囲の確認が拒む入力。どの前提がどう破れたかを選択肢で言う。

use thiserror::Error;

#[derive(Debug, Error, Clone, Copy, PartialEq)]
pub enum 布の長さと添字の確認Error {
    #[error("{名前}のバイト列長{実際}が期待{期待}と一致しない")]
    バイト列長不一致 { 名前: &'static str, 期待: usize, 実際: usize },
    #[error("{名前}の布粒子添字{添字}が粒子数{粒子数}の範囲外だった")]
    布粒子添字範囲外 { 名前: &'static str, 添字: u32, 粒子数: u32 },
}
