//! @explain @purpose @see 共有される骨の重みの組List: 頂点1つの骨の重みの組が5つ以上あるときの列を、複製せず `Arc` で共有して読むために包む値。
//! `骨の重みの組` は値として複製して渡す `M不変Data` であり、`M共有される不変Data` と同時に名乗れないため、共有する列はこの値で包む(設計オントロジー 2.5.3 の共通の法則3)。

use blitz_design::M共有される不変Data;

use super::骨の重みの組;

/// @explain 共有される骨の重みの組Listとは、頂点1つの骨の重みの組の列を、`Arc` で共有して読む1つの実体として包んだもののことである。`骨の重みの組List` が、配列に収まらない数の組を持つときに使う。
#[derive(Debug, PartialEq)]
pub(super) struct 共有される骨の重みの組List(Vec<骨の重みの組>);

impl M共有される不変Data for 共有される骨の重みの組List {}

impl 共有される骨の重みの組List {
    pub(super) fn from組list(組list: Vec<骨の重みの組>) -> Self {
        Self(組list)
    }

    // @explain 骨の重みの組の列。
    pub(super) fn 組list(&self) -> &[骨の重みの組] {
        &self.0
    }
}
