//! @explain @see クレートの名前とは、回帰テストディレクトリ外のテストが属するクレート(`crates` の下のクレートのディレクトリ名と `xtask`)の名前のことである。受け取るのはリポジトリのルートからの相対のソースのパスまたは台帳の表記、返すのは台帳の照合の単位である。
//! 参照: `.claude/規約/テストの方針.md` の「テストの方針」

use std::path::{Component, Path, PathBuf};

const 開発ツールのクレートの名前: &str = "xtask";
const クレートディレクトリの名前: &str = "crates";

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct クレートの名前(String);

impl クレートの名前 {
    pub fn from台帳の表記(表記: &str) -> Self {
        Self(表記.to_string())
    }

    /// @explain ソースのパスが属するクレートの名前。`crates` の下のクレートのディレクトリと `xtask` ディレクトリの外なら無い。
    pub fn fromソースのパス(パス: &Path) -> Option<Self> {
        let mut 部品一覧 = パス.components().filter_map(|部品| if let Component::Normal(名前) = 部品 { 名前.to_str() } else { None });
        match 部品一覧.next()? {
            先頭 if 先頭 == 開発ツールのクレートの名前 => Some(Self::from台帳の表記(先頭)),
            先頭 if 先頭 == クレートディレクトリの名前 => 部品一覧.next().map(Self::from台帳の表記),
            _ => None,
        }
    }

    pub fn 台帳の表記(&self) -> &str {
        &self.0
    }

    /// @explain クレートのディレクトリの、リポジトリのルートからの相対パス。
    pub fn ディレクトリのパス(&self) -> PathBuf {
        if self.0 == 開発ツールのクレートの名前 {
            PathBuf::from(開発ツールのクレートの名前)
        } else {
            Path::new(クレートディレクトリの名前).join(&self.0)
        }
    }
}
