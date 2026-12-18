//! @explain @purpose 通信で運ぶ、外の書き換えの扱いの表記。層3の `外の書き換えの扱い` に1対1で対応する、通信の形(JSON の文字列)の値である。層3は serde を持たないため、Web の契約が対応する型を持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::外の書き換えの扱い;
use serde::{Deserialize, Serialize};

/// @explain 外の書き換えの扱いの表記とは、ブラウザが保存の要求に付ける、保存先が外で書き換えられていたときに書かずに断るか、比べずに上書きするかの指定のことである。要求にこの欄が無ければ、書かずに断る。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub enum 外の書き換えの扱いの表記 {
    /// @explain 書く直前に保存先を比べ、外で書き換えられていたら書かずに断る。
    #[default]
    比べて断る,
    /// @explain 比べずに、保存先にあるものを捨てて書く。利用者が断りを見て「上書きする」を選んだときに使う。
    捨てて書く,
}

impl M不変Data for 外の書き換えの扱いの表記 {}
impl MValueObject for 外の書き換えの扱いの表記 {}

impl 外の書き換えの扱いの表記 {
    // @explain 通信の表記を、対応する層3の外の書き換えの扱いへ変える。
    pub(crate) fn to外の書き換えの扱い(self) -> 外の書き換えの扱い {
        match self {
            Self::比べて断る => 外の書き換えの扱い::比べて断る,
            Self::捨てて書く => 外の書き換えの扱い::捨てて書く,
        }
    }
}
