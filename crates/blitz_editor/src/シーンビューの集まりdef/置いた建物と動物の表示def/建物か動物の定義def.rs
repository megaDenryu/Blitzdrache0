//! @explain @see 建物か動物の定義: 置いた物が指す、置ける建物の定義か置ける動物の定義。見た目のプレハブのアセットの識別子と、お知らせに出す表示名を、定義の表から読む。
//! 参照: `_doc/設計/置いた建物と動物を部品のモデルで描く実装の設計.md` の判断3・判断4。

use blitz_chunk_editing_core::{動物定義の識別子, 建物定義の識別子};
use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::アセットの識別子;

/// @explain 建物か動物の定義とは、置ける建物の定義の識別子か、置ける動物の定義の識別子のどちらかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 建物か動物の定義 {
    建物(建物定義の識別子),
    動物(動物定義の識別子),
}

impl M不変Data for 建物か動物の定義 {}
impl MValueObject for 建物か動物の定義 {}

impl 建物か動物の定義 {
    /// @explain 定義に対応する見た目のプレハブのアセットの識別子。
    pub(crate) fn 見た目のプレハブのアセットの識別子(self) -> アセットの識別子 {
        match self {
            Self::建物(識別子) => 識別子.見た目のプレハブのアセットの識別子(),
            Self::動物(識別子) => 識別子.見た目のプレハブのアセットの識別子(),
        }
    }

    /// @explain 定義の表示名。お知らせ欄に出す。
    pub(crate) fn 表示名(self) -> &'static str {
        match self {
            Self::建物(識別子) => 識別子.表示名(),
            Self::動物(識別子) => 識別子.表示名(),
        }
    }
}
