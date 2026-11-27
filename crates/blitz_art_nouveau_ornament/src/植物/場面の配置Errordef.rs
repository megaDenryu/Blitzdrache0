//! 場面の配置Error。

use blitz_design::{MValueObject, M不変Data};

use super::茎の名前;

/// 場面の配置Errorとは、場面の定義をパネルへ当てはめられない理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 場面の配置Error {
    /// 後から付ける部品の付け先の名前が、どの根の茎の名前でもない。
    #[error("後から付ける部品の付け先「{}」が、根の茎の名前に無い", .0.文字列())]
    付け先の茎が無い(茎の名前),
    /// 後から付ける部品の付け先が1つも書かれていない。
    #[error("後から付ける部品の付け先が1つも書かれていない")]
    付け先が空,
}

impl M不変Data for 場面の配置Error {}
impl MValueObject for 場面の配置Error {}
