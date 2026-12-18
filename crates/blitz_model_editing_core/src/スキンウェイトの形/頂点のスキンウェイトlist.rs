//! @explain @purpose @see 頂点のスキンウェイトList: 頂点ごとのスキンウェイトの列を、複製せず `Arc` で共有して読むために包む値。
//! `頂点のスキンウェイト` は値として複製して渡す `M不変Data` であり、`M共有される不変Data` と同時に名乗れないため、共有する列はこの値で包む(設計オントロジー 2.5.3 の共通の法則3)。

use blitz_design::M共有される不変Data;

use super::頂点のスキンウェイト;

/// @explain 頂点のスキンウェイトListとは、ある形の頂点ごとのスキンウェイトを、その形の頂点の並び順に並べた列を、`Arc` で共有して読む1つの実体として包んだもののことである。
#[derive(Debug, Default, PartialEq)]
pub struct 頂点のスキンウェイトList(Vec<頂点のスキンウェイト>);

impl M共有される不変Data for 頂点のスキンウェイトList {}

impl FromIterator<頂点のスキンウェイト> for 頂点のスキンウェイトList {
    fn from_iter<I: IntoIterator<Item = 頂点のスキンウェイト>>(iterウェイト: I) -> Self {
        Self(iterウェイト.into_iter().collect())
    }
}

impl 頂点のスキンウェイトList {
    // @explain 頂点の並び順のスキンウェイトの列から作る。
    pub(crate) fn fromウェイトlist(ウェイトlist: Vec<頂点のスキンウェイト>) -> Self {
        Self(ウェイトlist)
    }

    /// @explain 頂点ごとのスキンウェイトの列。配列の添字が、形の中の頂点の番号である。
    pub fn ウェイトlist(&self) -> &[頂点のスキンウェイト] {
        &self.0
    }
}
