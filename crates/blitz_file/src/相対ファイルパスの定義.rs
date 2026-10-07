//! 相対ファイルパス: あるルートからの相対のファイルを、相対ディレクトリパスとファイル名の組で表す値。相対ディレクトリパスからしか作れず、子を作る口を持たない。

use std::fmt;

use super::ファイル名の定義::ファイル名;
use super::相対ディレクトリパスの定義::相対ディレクトリパス;

/// ルートからの相対のファイル。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 相対ファイルパス {
    ディレクトリ: 相対ディレクトリパス,
    名前: ファイル名,
}

impl 相対ファイルパス {
    pub(crate) fn ディレクトリと名前から作る(ディレクトリ: 相対ディレクトリパス, 名前: ファイル名) -> Self {
        Self { ディレクトリ, 名前 }
    }

    pub(crate) fn ディレクトリ(&self) -> &相対ディレクトリパス {
        &self.ディレクトリ
    }

    pub(crate) fn 名前(&self) -> &ファイル名 {
        &self.名前
    }
}

impl fmt::Display for 相対ファイルパス {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "{}{}", self.ディレクトリ, self.名前)
    }
}
