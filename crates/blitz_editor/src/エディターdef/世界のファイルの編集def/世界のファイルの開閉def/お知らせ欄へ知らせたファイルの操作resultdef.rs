//! お知らせ欄へ知らせたファイルの操作Result: 世界のファイルの開閉が、ファイルの操作を行って結果を画面のお知らせ欄へ出した後に返す値。
//! 操作の結果とお知らせ欄が変わったかは、いつも一緒に後始末Listへ変えるため、1つの値にする(`部品が求める後始末List::fromお知らせ欄へ知らせたファイルの操作result`)。

use blitz_chunk_editing_core::世界のファイルのreadError;
use blitz_editor_view::ファイルの操作Result;

/// お知らせ欄へ知らせたファイルの操作Resultとは、世界のファイルの操作Resultと、その結果をお知らせ欄へ出したらお知らせ欄が変わったかの組のことである。層4のファイルの操作Result(`ファイルの操作Result`)が複製できないため `M不変Data` を名乗れず、struct であるため `MResult`(列挙だけが名乗る)も名乗れない。そのため設計解釈マーカーを付けない。
#[derive(Debug)]
pub(in crate::エディターdef) struct お知らせ欄へ知らせたファイルの操作Result {
    結果: ファイルの操作Result<世界のファイルのreadError>,
    お知らせ欄が変わったか: bool,
}

impl お知らせ欄へ知らせたファイルの操作Result {
    /// 操作の結果と、お知らせ欄が変わったかから作る。
    pub(in crate::エディターdef) fn from結果とお知らせ欄が変わったか(結果: ファイルの操作Result<世界のファイルのreadError>, お知らせ欄が変わったか: bool) -> Self {
        Self { 結果, お知らせ欄が変わったか }
    }

    /// 世界のファイルの操作Result。
    pub(in crate::エディターdef) fn 結果(&self) -> &ファイルの操作Result<世界のファイルのreadError> {
        &self.結果
    }

    /// 世界のファイルの操作Resultを渡し切る。
    pub(in crate::エディターdef) fn into結果(self) -> ファイルの操作Result<世界のファイルのreadError> {
        self.結果
    }

    /// 結果をお知らせ欄へ出したら、お知らせ欄が変わったか。
    pub(in crate::エディターdef) fn お知らせ欄が変わったか(&self) -> bool {
        self.お知らせ欄が変わったか
    }
}
