//! DLLの名前: 取り込みの表に並ぶDLLの名前。ASCIIの文字列だけを受ける。
//!
//! Windows のファイルの名前は大文字と小文字を区別しない。そのため比べる口は、区別しない比べ方だけを持つ。

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DLLの名前(String);

impl DLLの名前 {
    /// 読み取りが、ASCIIであることを確かめた名前から作る。
    pub(super) fn new(名前: String) -> Self {
        Self(名前)
    }

    /// 大文字と小文字を区別せず、名前が全体で等しいか。
    pub fn 大文字と小文字を区別せず等しいか(&self, 他の名前: &str) -> bool {
        self.0.eq_ignore_ascii_case(他の名前)
    }

    /// 大文字と小文字を区別せず、名前が前置きで始まるか。
    pub fn 大文字と小文字を区別せず前置きで始まるか(&self, 前置き: &str) -> bool {
        self.0.get(..前置き.len()).is_some_and(|先頭| 先頭.eq_ignore_ascii_case(前置き))
    }
}

impl fmt::Display for DLLの名前 {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        書き手.write_str(&self.0)
    }
}
