//! @explain @purpose @contract @see ディレクトリList: `PATH` のように、環境変数が OS の区切りで並べた検索のディレクトリを、絶対ディレクトリパスの List として持つ値。
//!
//! List の1件ずつを生のパスで `join` させないために、絶対ディレクトリパスの List として渡す。作り方は裁定待ちの `from環境変数` と同じ扱いであり、使ってよいのはリポジトリの中で動く開発の道具だけである(`_doc/設計/パスの宣言.md`「ルートの作り方」)。

use super::絶対ディレクトリパスdef::絶対ディレクトリパス;

/// @explain 環境変数が並べた検索のディレクトリList。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ディレクトリList(Vec<絶対ディレクトリパス>);

impl ディレクトリList {
    /// @explain @contract 環境変数が OS の区切りで並べたディレクトリList。変数が無ければ空の List であり、絶対パスにできない1件は List から外す。
    pub fn from環境変数(変数名: &str) -> Self {
        let 値 = std::env::var_os(変数名).unwrap_or_default();
        Self(std::env::split_paths(&値).filter_map(|パス| 絶対ディレクトリパス::try_fromパス(パス).ok()).collect())
    }
}

impl IntoIterator for ディレクトリList {
    type Item = 絶対ディレクトリパス;
    type IntoIter = std::vec::IntoIter<絶対ディレクトリパス>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
