//! 置いた建物か動物の識別子: 世界のファイルに置いた建物1件か動物1匹を、種類と一緒に見分ける値。建物と動物の区画から合成したプレハブで、配置と合成したインスタンスを対応させる鍵に使う。
//! 参照: `_doc/設計/置いた建物と動物を部品のモデルで描く実装の設計.md` の判断5。

use blitz_chunk_editing_core::{動物の識別子, 建物の識別子};
use blitz_design::{MValueObject, M不変Data};

/// 置いた建物か動物の識別子とは、置いた建物の識別子か、置いた動物の識別子のどちらかのことである。
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum 置いた建物か動物の識別子 {
    建物(建物の識別子),
    動物(動物の識別子),
}

impl M不変Data for 置いた建物か動物の識別子 {}
impl MValueObject for 置いた建物か動物の識別子 {}
