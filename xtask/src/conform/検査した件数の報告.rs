//! @explain @purpose @contract @see 検査した件数とは、ある検査が対象にした入力の件数を、その対象の説明と一緒に持つ報告の値のことである。
//! 利用者は「違反0件」を全部を検査した結果と読むため、検査器は検査した件数を表示し、対象の総数と突き合わせて脱落に気づけるようにする。
//! 参照: `.claude/GlobalAI/rules/設計.md` の「検査器は解析できなかった入力を黙って対象から外してはならない」。

use std::fmt;

pub struct 検査した件数 {
    対象の説明: String,
    件数: usize,
}

impl 検査した件数 {
    pub const fn new(対象の説明: String, 件数: usize) -> Self {
        Self { 対象の説明, 件数 }
    }

    /// @explain @purpose 検査した件数そのもの。テストが、検査の工程が数えた件数を確かめるための口である。
    #[cfg(test)]
    pub const fn 件数(&self) -> usize {
        self.件数
    }
}

impl fmt::Display for 検査した件数 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[xtask] conform: {}を{}件検査した", self.対象の説明, self.件数)
    }
}
