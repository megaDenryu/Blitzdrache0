//! @explain @see 面の角のUVList: メッシュの面の角ごとの UV の列を、メッシュを複製するたびにコピーせず `Arc` で共有して読むために包む値。
//! `面の角のUV` は値として複製して渡す `M不変Data` であり、`M共有される不変Data` と同時に名乗れないため、共有する列はこの値で包む(設計オントロジー 2.5.3 の共通の法則3)。

use blitz_design::M共有される不変Data;

use super::面の角のUV;

/// @explain 面の角のUVListとは、1つのメッシュにおける面の角ごとの UV を面の角の並び順に並べた列であり、`Arc` で共有して読む1つの実体として包んだもののことである。
#[derive(Debug, PartialEq, Default)]
pub struct 面の角のUVList(Vec<面の角のUV>);

impl M共有される不変Data for 面の角のUVList {}

impl FromIterator<面の角のUV> for 面の角のUVList {
    fn from_iter<I: IntoIterator<Item = 面の角のUV>>(uviter: I) -> Self {
        Self(uviter.into_iter().collect())
    }
}

impl 面の角のUVList {
    // @explain 面の角の並び順の UV の列から作る。
    pub(crate) fn from_uvlist(uvlist: Vec<面の角のUV>) -> Self {
        Self(uvlist)
    }

    /// @contract 面の角ごとの UV の列。配列の添字が、メッシュの中の面の角の番号である。
    pub fn uvlist(&self) -> &[面の角のUV] {
        &self.0
    }
}
