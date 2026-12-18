//! @explain @contract 絶対ファイルパスの雛形: 実際のディレクトリと、その直下のファイル名の雛形の組。鍵を入れると絶対ファイルパスになる。
//!
//! 絶対ディレクトリパスへ相対ファイルパスの雛形を繋いだものからしか作れない。

use std::fmt;

use super::ファイル名の雛形def::ファイル名の雛形;
use super::名前を作れない理由def::名前の生成Error;
use super::絶対ディレクトリパスdef::絶対ディレクトリパス;
use super::絶対ファイルパスdef::絶対ファイルパス;

/// @explain 実際のディレクトリの直下の、鍵を入れて名前を決めるファイル。
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct 絶対ファイルパスの雛形 {
    ディレクトリ: 絶対ディレクトリパス,
    雛形: ファイル名の雛形,
}

impl 絶対ファイルパスの雛形 {
    pub(crate) fn fromディレクトリと雛形(ディレクトリ: 絶対ディレクトリパス, 雛形: ファイル名の雛形) -> Self {
        Self { ディレクトリ, 雛形 }
    }

    /// @explain @contract 鍵を入れたファイル。鍵の表記が入ったファイル名がファイル名の規則を破れば、作れない理由を返す。
    pub fn try_鍵を入れる(&self, 鍵: &impl fmt::Display) -> Result<絶対ファイルパス, 名前の生成Error> {
        let 名前 = self.雛形.try_鍵を入れる(鍵)?;
        Ok(絶対ファイルパス::from絶対のパス(self.ディレクトリ.直下のパス(名前.文字列())))
    }
}

impl fmt::Display for 絶対ファイルパスの雛形 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(フォーマッタ, "{}/{}", self.ディレクトリ, self.雛形)
    }
}
