//! 世界の点の投影結果を作れない理由。

use blitz_design::{MValueObject, M不変Data};

/// 世界の点の投影結果を作れない理由。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 世界の点の投影結果の生成Error {
    /// 0以下や無限や非数(NaN)では、画素の長さに映るワールドの長さが定まらない。
    #[error("1メートルあたりの画素の数{画素の数}が正の有限の数でない")]
    メートルあたりの画素の数が正の有限でない {
        /// 拒んだ画素の数。
        画素の数: f64,
    },
}

impl M不変Data for 世界の点の投影結果の生成Error {}
impl MValueObject for 世界の点の投影結果の生成Error {}
