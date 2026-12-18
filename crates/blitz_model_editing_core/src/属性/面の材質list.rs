//! @explain @purpose @see 面の材質List: メッシュの面ごとの材質の値の列を、メッシュを複製するたびにコピーせず `Arc` で共有して読むために包む値。
//! `面の材質` は値として複製して渡す `M不変Data` であり、`M共有される不変Data` と同時に名乗れないため、共有する列はこの値で包む(設計オントロジー 2.5.3 の共通の法則3。前例は `面の角のUVList`)。

use blitz_design::M共有される不変Data;

use crate::面の材質;

/// @explain 面の材質Listとは、1つのメッシュの面ごとの材質の値を面の並び順に並べた列であり、`Arc` で共有して読む1つの実体として包んだもののことである。
/// `Eq` を持つため、`Arc` どうしを比較するときは、同じ `Arc` であれば中身を見ずに等しいと判定する。
#[derive(Debug, PartialEq, Eq)]
pub struct 面の材質List(Vec<面の材質>);

impl M共有される不変Data for 面の材質List {}

impl FromIterator<面の材質> for 面の材質List {
    fn from_iter<I: IntoIterator<Item = 面の材質>>(材質iter: I) -> Self {
        Self(材質iter.into_iter().collect())
    }
}

impl 面の材質List {
    /// @explain @contract 面ごとの材質の値の列を返す。返される列の添字が、メッシュ内の面の番号に対応する。
    pub fn 面の材質list(&self) -> &[面の材質] {
        &self.0
    }
}
