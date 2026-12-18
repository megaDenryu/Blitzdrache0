//! @explain プレハブか骨格のファイルを読むときに失敗した場所。

use std::fmt;

use blitz_design::M不変Data;
use blitz_editor_core::プロジェクトフォルダーの中のファイルの位置;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum 読めなかった場所 {
    /// @explain プロジェクトフォルダーの下をたどれなかった。
    プロジェクトフォルダー,
    ファイル(プロジェクトフォルダーの中のファイルの位置),
    /// @explain プロジェクトフォルダーの下をたどる途中で、読めずに飛ばした項目があった。どの項目かは分からない。
    たどる途中で飛ばした項目,
}

impl M不変Data for 読めなかった場所 {}

impl fmt::Display for 読めなかった場所 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::プロジェクトフォルダー => write!(f, "プロジェクトフォルダー"),
            Self::ファイル(位置) => write!(f, "{}", 位置.to斜線で区切った表記()),
            Self::たどる途中で飛ばした項目 => write!(f, "プロジェクトフォルダーの下の一部の項目"),
        }
    }
}
