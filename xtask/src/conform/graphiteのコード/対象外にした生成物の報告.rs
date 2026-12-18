//! @explain @purpose @see 対象外にした生成物とは、ある検査がGraphiteの生成物と認めて対象から外したファイルの一覧を、外した検査の名前と一緒に持つ報告の値のことである。
//! 検査器は対象から外した入力の件数を報告する規約であり、利用者は「違反0件」を全部を検査した結果と読むため、外した件数と名前を並べて見せる。
//! 参照: `.claude/GlobalAI/rules/設計.md` の「検査器は解析できなかった入力を黙って対象から外してはならない」。

use std::fmt;
use std::path::PathBuf;

pub struct 対象外にした生成物 {
    外した検査: &'static str,
    パスlist: Vec<PathBuf>,
}

impl 対象外にした生成物 {
    pub const fn new(外した検査: &'static str, パスlist: Vec<PathBuf>) -> Self {
        Self { 外した検査, パスlist }
    }

    /// @explain 外したファイルの一覧。テストが、外したファイルを名前で確かめるための口である。
    #[cfg(test)]
    pub fn パスlist(&self) -> &[PathBuf] {
        &self.パスlist
    }
}

impl fmt::Display for 対象外にした生成物 {
    /// @explain 1行目に件数と外した検査を、続く行に外したファイルを1件ずつ書く。0件でも1行目は書き、外した生成物が無かったことを見せる。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "[xtask] conform: Graphiteの生成物{}件を「{}」の対象から外した(先頭の見出しと生成元の宣言が結び付いたファイルだけを外す)",
            self.パスlist.len(),
            self.外した検査
        )?;
        for パス in &self.パスlist {
            write!(f, "\n対象外: {}", パス.display())?;
        }
        Ok(())
    }
}
