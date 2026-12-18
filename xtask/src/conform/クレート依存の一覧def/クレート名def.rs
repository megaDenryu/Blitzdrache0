// @explain クレート名は、パッケージ宣言と依存宣言が名指すクレートの識別子である。
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::conform) struct クレート名(String);

impl クレート名 {
    pub(in crate::conform) fn from宣言の名前(名前: &str) -> Self {
        Self(名前.to_string())
    }

    pub(in crate::conform) fn 文字列(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for クレート名 {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き手, "{}", self.0)
    }
}
