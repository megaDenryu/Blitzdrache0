//! 目録のファイルのJSONのparseError: 目録のファイルの中身を、JSON として、または目録のファイルの形として読めなかったときの、行と列と理由の文字列。
//! `serde_json::Error` は複製も比較もできないので、必要な情報だけをこの型へ写して持つ。読めなかった理由を層6が目録の状態として持ち、層4のパネルの約束の関連型(`Clone + PartialEq` を求める)で届けるためである(契約B5)。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// 目録のファイルのJSONのparseErrorとは、目録のファイルの中身を JSON の目録のファイルの形として読めなかった、行と列と理由の文字列の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 目録のファイルのJSONのparseError {
    行: usize,    // 1から数える。serde_json が位置情報を持たないときは0
    列: usize,    // 1から数える。serde_json が位置情報を持たないときは0
    説明: String, // serde_json が書いたエラー内容の文字列。行と列を含む
}

impl M不変Data for 目録のファイルのJSONのparseError {}
impl MValueObject for 目録のファイルのJSONのparseError {}

impl 目録のファイルのJSONのparseError {
    /// 読めなかった行。1から数え、位置が分からなければ0である。
    pub fn 行(&self) -> usize {
        self.行
    }

    /// 読めなかった列。1から数え、位置が分からなければ0である。
    pub fn 列(&self) -> usize {
        self.列
    }

    /// 読めなかった理由を表す文字列。
    pub fn 説明(&self) -> &str {
        &self.説明
    }
}

impl From<serde_json::Error> for 目録のファイルのJSONのparseError {
    fn from(理由: serde_json::Error) -> Self {
        Self {
            行: 理由.line(),
            列: 理由.column(),
            説明: 理由.to_string(),
        }
    }
}

impl fmt::Display for 目録のファイルのJSONのparseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.説明)
    }
}

impl std::error::Error for 目録のファイルのJSONのparseError {}
