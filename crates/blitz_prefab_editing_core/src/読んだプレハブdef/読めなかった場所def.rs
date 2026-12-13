//! プレハブか骨格のファイルを読むときに失敗した場所。

use std::fmt;

use blitz_design::M不変Data;
use blitz_editor_core::プロジェクトフォルダーの中のファイルの位置;

/// 読めなかった場所とは、プレハブと骨格のファイルを読むときに失敗した、プロジェクトフォルダーそのものか、プロジェクトフォルダーの中のファイル1つのことである。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum 読めなかった場所 {
    /// プロジェクトフォルダーの下をたどれなかったか、たどる途中で読めずに飛ばした項目があった。
    プロジェクトフォルダー,
    /// プロジェクトフォルダーの中のファイル1つ。
    ファイル(プロジェクトフォルダーの中のファイルの位置),
}

impl M不変Data for 読めなかった場所 {}

impl fmt::Display for 読めなかった場所 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::プロジェクトフォルダー => write!(f, "プロジェクトフォルダー"),
            Self::ファイル(位置) => write!(f, "{}", 位置.to斜線で区切った表記()),
        }
    }
}
