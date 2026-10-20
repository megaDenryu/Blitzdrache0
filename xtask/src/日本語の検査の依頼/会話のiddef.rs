//! 会話のid: agy が1回の会話に付けた識別子。agy の会話の置き場(`~/.gemini/antigravity-cli/brain/`)の直下のディレクトリの名前と同じ文字列であり、`agy --conversation` で会話を再開するときに渡す。

use std::fmt;

/// agy の会話の識別子。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 会話のid(String);

impl 会話のid {
    /// 会話の置き場の直下のディレクトリの名前を持つ。
    pub(crate) fn new(名前: String) -> Self {
        Self(名前)
    }
}

impl fmt::Display for 会話のid {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き先, "{}", self.0)
    }
}
