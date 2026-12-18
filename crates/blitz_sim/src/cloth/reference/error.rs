//! @explain 布の参照計算が拒む入力の包み。

use thiserror::Error;

use crate::xpbd::{コンプライアンスの生成Error, 曲げのコンプライアンスの生成Error};
use crate::拘束グラフ::点添字;

#[derive(Debug, Clone, Copy, PartialEq, Error)]
pub enum 布の参照計算Error {
    #[error("拘束の係数を導けない: {0}")]
    係数を導けない(#[from] コンプライアンスの生成Error),
    #[error("曲げ拘束の係数を導けない: {0}")]
    曲げの係数を導けない(#[from] 曲げのコンプライアンスの生成Error),
    #[error("目標拘束の粒子添字{添字:?}が布の粒子数{粒子数}の範囲外である")]
    目標拘束の粒子添字が布の範囲外 { 添字: 点添字, 粒子数: usize },
}
