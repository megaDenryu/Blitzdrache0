//! @explain 場面の配置Error。

use blitz_design::{MValueObject, M不変Data};

use super::茎の名前;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 場面の配置Error {
    /// @contract 後から付ける部品の付け先の名前が、どの根の茎の名前でもない。
    #[error("後から付ける部品の付け先「{}」が、根の茎の名前に無い", .0.文字列())]
    付け先の茎が無い(茎の名前),
    /// @contract 後から付ける部品の付け先が1つも書かれていない。
    #[error("後から付ける部品の付け先が1つも書かれていない")]
    付け先が空,
    /// @contract パネルの大きさから求めた基準の長さが、正の有限の値でないか、小さすぎて茎の伸びる時間が有限にならない。
    #[error("パネルの大きさから求めた基準の長さが、正の有限の値でないか、小さすぎて茎の伸びる時間が有限にならない")]
    基準の長さが使えない,
}

impl M不変Data for 場面の配置Error {}
impl MValueObject for 場面の配置Error {}
