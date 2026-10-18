//! 検証の指定とは、`cargo xtask verify` を途中の検証として回すか、マージの前の最後の検証として回すかの区別のことである。
//!
//! 指定が決めるのは、段の列のうち2つだけである。マージの前の検証だけが、足場の試験の消し忘れを調べる段(scaffold-check)を conform の次に足し、clippy の段で dead_code を数える。
//! 途中の検証が dead_code を数えないのは、後の単位が呼ぶ予定の宣言が途中では必ず使われていない状態になるためである。
//! 参照: CLAUDE.md「作業の型を最初に決める」の dead_code の項目と「テストの方針」

use super::検証列errordef::検証列Error;

pub(crate) const マージの前の旗: &str = "--before-merge";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum 検証の指定 {
    途中,
    マージの前,
}

impl 検証の指定 {
    /// `verify` コマンドの引数から指定を読む。知らない引数は、無言で無視せず破れとして返す。
    pub fn try_from引数(引数一覧: &[String]) -> Result<Self, 検証列Error> {
        let mut 指定 = Self::途中;
        for 引数 in 引数一覧 {
            if 引数 == マージの前の旗 {
                指定 = Self::マージの前;
            } else {
                return Err(検証列Error::知らない引数 { 引数: 引数.clone() });
            }
        }
        Ok(指定)
    }

    /// conform の次に、足場の試験の消し忘れを調べる段を足すか。
    pub fn 足場の試験の段を含むか(self) -> bool {
        self == Self::マージの前
    }

    /// cargo の段の既定の引数の後ろへ足す引数。途中の検証の clippy だけが dead_code の警告を許す。
    pub fn cargoの段へ足す引数(self, 段の名前: &str) -> &'static [&'static str] {
        match (self, 段の名前) {
            (Self::途中, "clippy") => &["-A", "dead_code"],
            _ => &[],
        }
    }
}
