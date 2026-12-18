//! @explain @see 表の頁: 書き出しが1枚の絵に描く、カタログの表の一部。1つの節の、続いた状態の列と続いた行である。書き出しは、表が途中で切れずにウインドウへ収まるよう、頁を1つずつ描いて書き出す。
//! 頁を描くときは、列の見出しの行・節の見出し・部品の名前の列を毎回並べる(`カタログの画面def/見本の表を組む.rs`)。頁に分ける前の節の全体は、書き出しの `頁に分ける節` が持ち、頁は節から切り出して作る。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::見本の行::{並べる行, 見本の状態};

/// @explain 表の頁とは、書き出しが1枚の絵に描く、カタログの表のうち1つの節の見出しと、その節の続いた行と、続いた状態の列を、表の順のまま切り出したもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 表の頁 {
    節の見出し: &'static str,
    列list: Vec<見本の状態>, // 状態の列。表の列の順
    行list: Vec<並べる行>,   // 節の中の行。表の行の順
}
impl M不変Data for 表の頁 {}
impl MValueObject for 表の頁 {}

impl 表の頁 {
    pub(crate) fn from節の見出しと列と行(節の見出し: &'static str, 列list: Vec<見本の状態>, 行list: Vec<並べる行>) -> Self {
        Self { 節の見出し, 列list, 行list }
    }

    pub(crate) const fn 節の見出し(&self) -> &'static str {
        self.節の見出し
    }

    /// @contract 頁に入れた状態の列。表の列の順である。
    pub(crate) fn 列list(&self) -> &[見本の状態] {
        &self.列list
    }

    /// @contract 頁に入れた行。節の中の順である。
    pub(crate) fn 行list(&self) -> &[並べる行] {
        &self.行list
    }
}

// @explain 節の見出しと、入れた列と行の範囲(最初と最後の名前と数)を1行で書く。書き出しが頁ごとに標準出力へ出し、収まらない頁の失敗の文にも使う。
impl fmt::Display for 表の頁 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        let 列の名前list: Vec<&str> = self.列list.iter().map(|列| 列.名前()).collect();
        let 行の名前list: Vec<&str> = self.行list.iter().map(|行| 行.名前()).collect();
        write!(フォーマッタ, "節 {}、列 {}、行 {}", self.節の見出し, 範囲の表記(&列の名前list), 範囲の表記(&行の名前list))
    }
}

// @explain 渡された名前を、最初と最後の名前と数で「最初〜最後(数)」と書く。1つだけなら、その名前と数を書く。
fn 範囲の表記(名前list: &[&str]) -> String {
    match 名前list {
        [] => "無し".to_owned(),
        [名前] => format!("{名前}(1個)"),
        [最初, .., 最後] => format!("{最初}〜{最後}({}個)", 名前list.len()),
    }
}
