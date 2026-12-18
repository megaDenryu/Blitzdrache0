//! 器官の付き方。

use blitz_design::{MValueObject, M不変Data};

/// @proof 器官の付き方とは、器官が茎のどこに付いて、いつ開き始めるかの2通りのことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 器官の付き方 {
    /// @explain 茎の上の位置に付く。親の茎の先端が付け根に届いた時刻から開き始める。
    茎の上に付く {
        /// @explain 茎の上の位置(0〜1)。
        付け根: f64,
    },
    /// @explain 伸びている先端に付いて、茎と一緒に育つ。茎の伸びが開き始めを超えたところから開く。
    先端に付く {
        /// @explain @contract 茎の伸びのどこから開き始めるか(0〜1)。省くと0である。
        開き始め: f64,
    },
}

impl M不変Data for 器官の付き方 {}
impl MValueObject for 器官の付き方 {}
