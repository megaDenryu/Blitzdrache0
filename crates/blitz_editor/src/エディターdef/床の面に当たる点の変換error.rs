//! 床の面に当たる点の変換Error: 落とした光線が床の面に当たる点を、置くインスタンスのローカル変換にできない理由。光線が床に当たらないことは、この失敗に含めない(その場合は原点に置く)。
//! 理由は、利用者へ見せる日本語の文であり、層6がお知らせ欄の案内にする。

use std::fmt;

use blitz_design::{MValueObject, M不変Data};

/// 床の面に当たる点の変換Errorとは、光線が床の面に当たったのに、当たる点を単精度のローカル変換へ変換できなかった理由のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) enum 床の面に当たる点の変換Error {
    /// 当たる点の成分が、有限でないか、単精度の範囲に収まらない。
    当たる点を単精度へ狭められない,
    /// 当たる点の位置から、ローカル変換の値を作る関数が断った。
    置き方を作れない {
        /// 断った理由の文。
        理由: String,
    },
}

impl M不変Data for 床の面に当たる点の変換Error {}
impl MValueObject for 床の面に当たる点の変換Error {}

impl fmt::Display for 床の面に当たる点の変換Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::当たる点を単精度へ狭められない => write!(f, "落とした所の床の点が、有限でないか、単精度の範囲に収まらない"),
            Self::置き方を作れない { 理由 } => write!(f, "落とした所の床の点から置き方を作れない: {理由}"),
        }
    }
}
