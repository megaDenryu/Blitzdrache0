//! 表の頁: カタログの表から、1つの節の、続いた状態の列と続いた行を切り出したもの。書き出しは、表が切れずにウインドウへ収まるよう、頁を1つずつ描いて書き出す。
//! 頁を描くときは、列の見出しの行・節の見出し・部品の名前の列を毎回並べる(`カタログの画面def/見本の表を組む.rs`)。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

use crate::見本の行::{並べる行, 見本の状態};

/// 表の頁とは、カタログの表のうち、1つの節の見出しと、その節の続いた行と、続いた状態の列を、表の順のまま切り出したもののことである。節の全部の行と全部の状態の列を持つ頁を、節の全体と呼ぶ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 表の頁 {
    節の見出し: &'static str,
    列list: Vec<見本の状態>, // 状態の列。表の列の順
    行list: Vec<並べる行>,   // 節の中の行。表の行の順
}
impl M不変Data for 表の頁 {}
impl MValueObject for 表の頁 {}

impl 表の頁 {
    /// 節の見出しと、切り出した状態の列と行から作る。
    pub(crate) fn from節の見出しと列と行(節の見出し: &'static str, 列list: Vec<見本の状態>, 行list: Vec<並べる行>) -> Self {
        Self { 節の見出し, 列list, 行list }
    }

    /// 節の見出しと、その節の全部の行から、全部の状態の列を持つ節の全体を作る。
    pub(crate) fn from節の見出しと全部の行(節の見出し: &'static str, 行list: &[並べる行]) -> Self {
        Self::from節の見出しと列と行(節の見出し, 見本の状態::全部.to_vec(), 行list.to_vec())
    }

    /// 節の見出し。
    pub(crate) const fn 節の見出し(&self) -> &'static str {
        self.節の見出し
    }

    /// 頁に入れた状態の列。表の列の順である。
    pub(crate) fn 列list(&self) -> &[見本の状態] {
        &self.列list
    }

    /// 頁に入れた行。節の中の順である。
    pub(crate) fn 行list(&self) -> &[並べる行] {
        &self.行list
    }
}

// 節の見出しと、入れた列と行の範囲(最初と最後の名前と数)を1行で書く。書き出しが頁ごとに標準出力へ出し、収まらない頁の失敗の文にも使う。
impl fmt::Display for 表の頁 {
    fn fmt(&self, フォーマッタ: &mut fmt::Formatter<'_>) -> fmt::Result {
        let 列の名前list: Vec<&str> = self.列list.iter().map(|列| 列.名前()).collect();
        let 行の名前list: Vec<&str> = self.行list.iter().map(|行| 行.名前()).collect();
        write!(フォーマッタ, "節 {}、列 {}、行 {}", self.節の見出し, 範囲の文(&列の名前list), 範囲の文(&行の名前list))
    }
}

// 名前の並びを、最初と最後の名前と数で「最初〜最後(数)」と書く。1つだけなら、その名前と数を書く。
fn 範囲の文(名前list: &[&str]) -> String {
    match 名前list {
        [] => "無し".to_owned(),
        [名前] => format!("{名前}(1個)"),
        [最初, .., 最後] => format!("{最初}〜{最後}({}個)", 名前list.len()),
    }
}
