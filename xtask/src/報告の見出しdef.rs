//! @purpose @explain アプリの終了時報告の行の見出し。文字列を私有し、行との照合と、見出しに続く本文の取り出しだけを外へ出す。
//!
//! 見出しを裸の文字列で配ると、受け取った側がそれぞれの流儀で照合を書く。実際に、字下げを落としてから
//! 先頭一致を見る入口と、行に含むかだけを見る入口と、先頭一致の後に別々の数の読み方をする入口の3つに分かれていた。
//! 照合の仕方が入口ごとに違うと、報告の書式が変わったときに一部の入口だけが静かに読めなくなる。
//!
//! 文字列を所有する形にするのは、パス別や距離区分別の見出しを実行時に組み立てる読み取りがあるためである。
//! 原文のリテラルは借りたまま持てるため、固定の見出しに確保の計算コストは掛からない。

use std::borrow::Cow;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 報告の見出し(Cow<'static, str>);

impl 報告の見出し {
    pub const fn from定数(文字列: &'static str) -> Self {
        Self(Cow::Borrowed(文字列))
    }

    /// @explain 実行時に組み立てた文字列から作る。パス名や距離区分の番号を含む見出しがこの口を通る。
    pub fn from組み立てた文字列(文字列: String) -> Self {
        Self(Cow::Owned(文字列))
    }

    /// @explain 借りた文字列をコピーして作る。見出しの文字列を引数で受け取る読み取りの関数がこれを使う。
    pub fn from借りた文字列(文字列: &str) -> Self {
        Self(Cow::Owned(文字列.to_string()))
    }

    /// @purpose その行がこの見出しで始まるか。字下げは落としてから見る。報告は入れ子の深さで字下げされるためである。
    pub fn 行の始まりか(&self, 行: &str) -> bool {
        行.trim_start().starts_with(self.0.as_ref())
    }

    /// @explain 標準出力からこの見出しの行を探す。見つからないことを失敗と読み替えず、無いことを返す。
    pub fn find行<'a>(&self, 標準出力: &'a str) -> Option<&'a str> {
        標準出力.lines().find(|行| self.行の始まりか(行))
    }

    /// @explain 見出しに続く本文。前後の空白は落とす。行がこの見出しで始まらないときは行そのものを返す。
    pub fn 見出しに続く本文<'a>(&self, 行: &'a str) -> &'a str {
        行.trim_start().trim_start_matches(self.0.as_ref()).trim()
    }
}

/// @purpose 誤りの文面へ文字列を埋めるための境界。生の文字列へ戻すのはここだけである。
impl fmt::Display for 報告の見出し {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}
