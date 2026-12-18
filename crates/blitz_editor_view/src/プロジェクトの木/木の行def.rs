//! @explain 木の行: プロジェクトの木に今見えている行1つ。フォルダーの行かファイルの行であり、字下げの深さと名前を持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::プロジェクトフォルダーの中のフォルダーの位置;

use super::木に出すファイルdef::木に出すファイル;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 木の行 {
    フォルダー {
        位置: プロジェクトフォルダーの中のフォルダーの位置,
        /// @explain 親の下での名前。
        名前: String,
        /// @explain 根からの深さ。直下の項目は0。
        深さ: usize,
        開いているか: bool,
    },
    ファイル {
        ファイル: 木に出すファイル,
        /// @explain 親の下での名前。
        名前: String,
        /// @explain 根からの深さ。直下の項目は0。
        深さ: usize,
    },
}

impl M不変Data for 木の行 {}
impl MValueObject for 木の行 {}

impl 木の行 {
    /// @purpose @explain プロジェクトフォルダーからの相対の、斜線で区切った表記。行を見分けるために使う。
    pub fn 位置の表記(&self) -> String {
        match self {
            Self::フォルダー { 位置, .. } => 位置.to斜線で区切った表記(),
            Self::ファイル { ファイル, .. } => ファイル.位置().to斜線で区切った表記(),
        }
    }

    pub fn 深さ(&self) -> usize {
        match self {
            Self::フォルダー { 深さ, .. } | Self::ファイル { 深さ, .. } => *深さ,
        }
    }
}
