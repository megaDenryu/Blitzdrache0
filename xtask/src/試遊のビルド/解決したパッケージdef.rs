//! @explain @contract 解決したパッケージ: cargo が依存の解決で選んだパッケージを、名前と版の組で見分ける値。
//!
//! 名前が同じで版が違うパッケージは、別のパッケージである。共有DLLの依存の包含の確認は、この組で比べる。版が合わない依存も、ゲームのDLLが共有DLLと別の写しを持つことになるためである。

use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct 解決したパッケージ {
    名前: String,
    版: String,
}

impl 解決したパッケージ {
    pub(super) fn new(名前: String, 版: String) -> Self {
        Self { 名前, 版 }
    }

    pub(super) fn 名前(&self) -> &str {
        &self.名前
    }
}

impl fmt::Display for 解決したパッケージ {
    fn fmt(&self, 書き手: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(書き手, "{} {}", self.名前, self.版)
    }
}
