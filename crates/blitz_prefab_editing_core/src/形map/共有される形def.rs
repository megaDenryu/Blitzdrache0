//! @proof @purpose @explain @see 共有される形: 形Mapの形を、複製せず `Arc` で共有して読むために包む値。自動保存のためにプレハブを複製するときと、部分木を複製するときに、形を複製しないためである。
//! `形` は値として複製して渡す `M不変Data` であり、`M共有される不変Data` と同時に名乗れないため、共有する形はこの値で包む(設計オントロジー 2.5.3 の共通の法則3)。
//! 書き換えるときは、ほかに共有する所が無ければ包みを外して書き換えを当て、あれば形を複製して当てる(形の `Clone`。積み重ねから作り直さない)。

use std::sync::Arc;

use blitz_design::M共有される不変Data;
use blitz_model_editing_core::形;

/// @proof 共有される形とは、形1つを、`Arc` で共有して読む1つの実体として包んだもののことである。
#[derive(Debug, PartialEq)]
pub struct 共有される形(形);

impl M共有される不変Data for 共有される形 {}

impl 共有される形 {
    pub fn from形(形: 形) -> Self {
        Self(形)
    }

    pub fn 形(&self) -> &形 {
        &self.0
    }

    // @explain 共有している形を、書き換えるために取り出す。ほかに共有する所が無ければ包みを外し、あれば形を複製する。
    pub(crate) fn into書き換え用の形(共有: Arc<Self>) -> 形 {
        match Arc::try_unwrap(共有) {
            Ok(包み) => 包み.0,
            Err(共有) => 共有.0.clone(),
        }
    }
}
