//! @explain 取り込むglTFのparseError: glTF のバイト列を読めなかった理由。壊れたファイルと、必須の拡張を断る。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 取り込むglTFのparseError {
    /// @external ファイルが壊れているか、glTF 2.0 の形式の検査を通らない。
    #[error("glTF を読めない: {理由}")]
    読めない {
        理由: String,
    },
    /// @external 読まないと正しい形や色にならない拡張が、必須とされている。
    #[error("このファイルは、読まないと正しい形や色にならない拡張を必須としている: {}", .名前list.join("、"))]
    必須の拡張がある {
        名前list: Vec<String>,
    },
}

impl M不変Data for 取り込むglTFのparseError {}
impl MValueObject for 取り込むglTFのparseError {}
