//! @explain @contract 相対ファイルパスの雛形: あるルートからの相対のディレクトリと、鍵を入れてファイル名を作る雛形の組。相対ディレクトリパスからしか作れない。

use std::fmt;

use super::ファイル名の雛形def::ファイル名の雛形;
use super::相対ディレクトリパスdef::相対ディレクトリパス;

/// @explain ルートからの相対のディレクトリと、その直下のファイル名の雛形。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 相対ファイルパスの雛形 {
    ディレクトリ: 相対ディレクトリパス,
    雛形: ファイル名の雛形,
}

impl 相対ファイルパスの雛形 {
    pub(crate) fn fromディレクトリと雛形(ディレクトリ: 相対ディレクトリパス, 雛形: ファイル名の雛形) -> Self {
        Self { ディレクトリ, 雛形 }
    }

    pub(crate) fn ディレクトリ(&self) -> &相対ディレクトリパス {
        &self.ディレクトリ
    }

    pub(crate) fn 雛形(&self) -> ファイル名の雛形 {
        self.雛形
    }
}

impl fmt::Display for 相対ファイルパスの雛形 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "{}{}", self.ディレクトリ, self.雛形)
    }
}
