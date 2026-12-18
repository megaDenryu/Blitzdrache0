//! @explain @see 頂点・画素段のSPIR-Vバイト列を保持する値オブジェクトと、エンジンが受け取ったSPIR-Vへの加工。
//! 加工は現在1つだけあり、シーンの頂点段の位置の組み込み出力へ不変装飾を付ける工程(`位置の不変装飾`)である。
//!
//! 参照: `_doc/開発スレッド/開発スレッド_2026-07-20_M0実装.md`「判断10」。

#[path = "シェーダーの組/位置の不変装飾.rs"]
pub(crate) mod 位置の不変装飾;

pub use 位置の不変装飾::{try_位置の不変装飾を付ける, 位置の不変装飾Error};

use thiserror::Error;

#[derive(Debug, Error, Clone, Copy, PartialEq, Eq)]
pub enum シェーダーError {
    #[error("シェーダーのSPIR-Vバイト列が空だった")]
    空のバイト列, // 頂点・画素段いずれかのSPIR-Vバイト列が空だった
    #[error("シェーダーのSPIR-Vバイト長が4の倍数でなかった: {0}バイト")]
    非4バイト整列(usize), // SPIR-Vは32bit語単位のバイナリ形式のため、バイト長は4の倍数であるべき

    #[error("頂点段へ位置の不変装飾を付けられなかった: {0}")]
    位置の不変装飾を付けられない(#[from] 位置の不変装飾Error), // 深度プリパスと色パスが同じ位置を出す根拠が立たないため生成を通さない
}

/// @explain グラフィックスパイプライン1本ぶんの頂点・画素段SPIR-Vを保持する値オブジェクト。
#[derive(Debug, Clone)]
pub struct シェーダー {
    頂点spirv: Vec<u8>,
    画素段spirv: Vec<u8>,
}

impl シェーダー {
    /// @explain @contract 各バイト列が空でなく4の倍数長であることを検証して生成する。
    pub fn try_new(頂点spirv: Vec<u8>, 画素段spirv: Vec<u8>) -> Result<Self, シェーダーError> {
        for バイト列 in [&頂点spirv, &画素段spirv] {
            if バイト列.is_empty() {
                return Err(シェーダーError::空のバイト列);
            }
            if バイト列.len() % 4 != 0 {
                return Err(シェーダーError::非4バイト整列(バイト列.len()));
            }
        }
        Ok(Self { 頂点spirv, 画素段spirv })
    }

    pub(crate) fn 頂点コード(&self) -> &[u8] {
        &self.頂点spirv
    }

    pub(crate) fn 画素段コード(&self) -> &[u8] {
        &self.画素段spirv
    }
}
