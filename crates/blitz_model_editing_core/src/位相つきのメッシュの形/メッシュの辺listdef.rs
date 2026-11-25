//! メッシュの辺List: 位相つきのメッシュが持つ辺の列を、頂点の位置だけが違うメッシュどうしで複製せず `Arc` で共有して読むために包む値。
//! `メッシュの辺` は値として複製して渡す `M不変Data` であり、`M共有される不変Data` と同時に名乗れないため、共有する列はこの値で包む(設計オントロジー 2.5.3 の共通の法則3)。

use blitz_design::M共有される不変Data;

use super::メッシュの辺;

/// メッシュの辺Listとは、1つのメッシュの、面の角から決まる重ならない辺を、メッシュの中の辺の番号の順に並べた列を、`Arc` で共有して読む1つの実体として包んだもののことである。
#[derive(Debug, PartialEq)]
pub(super) struct メッシュの辺List(Vec<メッシュの辺>);

impl M共有される不変Data for メッシュの辺List {}

impl メッシュの辺List {
    pub(super) fn from辺list(辺list: Vec<メッシュの辺>) -> Self {
        Self(辺list)
    }

    // 辺の列。配列の添字が、メッシュの中の辺の番号である。
    pub(super) fn 辺list(&self) -> &[メッシュの辺] {
        &self.0
    }
}
