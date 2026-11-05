//! 帯へ知らせたファイルの操作の結果: 世界のファイルの開閉が、ファイルの操作を行って結果を画面のお知らせの帯へ出した後に返す値。
//! 操作の結果と帯が変わったかは、いつも一緒に後始末の並びへ変えるため、1つの値にする(`部品が求める後始末List::from帯へ知らせたファイルの操作の結果`)。

use blitz_chunk_editing_core::世界のファイルの読み込みError;
use blitz_design::{MResult, M不変Data};
use blitz_editor_view::ファイルの操作Result;

/// 帯へ知らせたファイルの操作Resultとは、世界のファイルの操作の結果と、その結果をお知らせの帯へ出したら帯が変わったかの組のことである。
#[derive(Debug)]
pub(in crate::エディターdef) struct 帯へ知らせたファイルの操作Result {
    結果: ファイルの操作Result<世界のファイルの読み込みError>,
    帯が変わったか: bool,
}

impl M不変Data for 帯へ知らせたファイルの操作Result {}
impl MResult for 帯へ知らせたファイルの操作Result {}

impl 帯へ知らせたファイルの操作Result {
    /// 操作の結果と、帯が変わったかから作る。
    pub(in crate::エディターdef) fn from結果と帯が変わったか(結果: ファイルの操作Result<世界のファイルの読み込みError>, 帯が変わったか: bool) -> Self {
        Self { 結果, 帯が変わったか }
    }

    /// 世界のファイルの操作の結果。
    pub(in crate::エディターdef) fn 結果(&self) -> &ファイルの操作Result<世界のファイルの読み込みError> {
        &self.結果
    }

    /// 世界のファイルの操作の結果を渡し切る。
    pub(in crate::エディターdef) fn into結果(self) -> ファイルの操作Result<世界のファイルの読み込みError> {
        self.結果
    }

    /// 結果をお知らせの帯へ出したら、帯が変わったか。
    pub(in crate::エディターdef) fn 帯が変わったか(&self) -> bool {
        self.帯が変わったか
    }
}
