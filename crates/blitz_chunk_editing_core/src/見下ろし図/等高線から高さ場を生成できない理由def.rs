//! @explain @purpose 等高線の一覧から高さ場を生成できない理由。お知らせ欄へ出す文はこの値から作る。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 等高線からの高さ場の生成Error {
    #[error("等高線が1本も無いため高さ場を生成できない")]
    等高線が1本も無い,
    /// @explain @contract 2つの等高線が同じ格子点に、0.0001メートルより大きく違う高さを拘束している。
    #[error("等高線{先の等高線の番号}と等高線{後の等高線の番号}が格子点(東{東の添字}, 南{南の添字})で異なる高さを拘束している: {先の高さ:?} と {後の高さ:?}")]
    異なる高さを拘束している {
        /// @explain 先にその格子点を固定した等高線の、一覧の中の番号。
        先の等高線の番号: usize,
        /// @explain 後からその格子点を固定しようとした等高線の、一覧の中の番号。
        後の等高線の番号: usize,
        東の添字: u16,
        南の添字: u16,
        先の高さ: メートル,
        後の高さ: メートル,
    },
}

impl M不変Data for 等高線からの高さ場の生成Error {}
impl MValueObject for 等高線からの高さ場の生成Error {}
