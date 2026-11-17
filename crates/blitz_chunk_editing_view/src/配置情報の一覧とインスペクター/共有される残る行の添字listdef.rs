//! 共有される残る行の添字List: 絞り込みの後に残る行の添字のListを、複製せず `Arc` で共有して読むために包む値。
//! 一覧のパネルは描画ごとに値として作り直されるため、添字のListは1つの実体を `Arc` で共有する。`M不変Data` の型は `Arc` の中身を持てないため、共有する側はこの値で包む(設計オントロジー 2.5.3 の共通の法則3)。

use blitz_design::M共有される不変Data;

/// 共有される残る行の添字Listとは、一覧の行のListのうち、名前が絞り込みの文字列を含む行の添字のListを、`Arc` で共有して読む1つの実体として包んだもののことである。
#[derive(Debug, PartialEq, Default)]
pub struct 共有される残る行の添字List {
    添字list: Vec<usize>,
}

impl M共有される不変Data for 共有される残る行の添字List {}

impl 共有される残る行の添字List {
    /// 添字のListを包む。
    pub fn new(添字list: Vec<usize>) -> Self {
        Self { 添字list }
    }

    /// 包んだ添字のList。
    pub fn 添字list(&self) -> &[usize] {
        &self.添字list
    }
}
