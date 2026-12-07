//! メッシュの面List: 位相つきのメッシュが持つ面の列を、頂点の位置だけが違うメッシュどうしで複製せず `Arc` で共有して読むために包む値。
//! `メッシュの面` は値として複製して渡す `M不変Data` であり、`M共有される不変Data` と同時に名乗れないため、共有する列はこの値で包む(設計オントロジー 2.5.3 の共通の法則3)。

use blitz_design::M共有される不変Data;

use super::メッシュの面;

/// メッシュの面Listとは、1つのメッシュの面を、メッシュの中の面の番号の順に並べた列を、`Arc` で共有して読む1つの実体として包んだもののことである。
#[derive(Debug, PartialEq)]
pub(super) struct メッシュの面List(Vec<メッシュの面>);

impl M共有される不変Data for メッシュの面List {}

impl メッシュの面List {
    pub(super) fn from面list(面list: Vec<メッシュの面>) -> Self {
        Self(面list)
    }

    // 面の列。配列の添字が、メッシュの中の面の番号である。
    pub(super) fn 面list(&self) -> &[メッシュの面] {
        &self.0
    }
}
