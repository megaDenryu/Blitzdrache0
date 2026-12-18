//! @explain 箱の寸法の生成Error: 箱の寸法Parameterが、箱の寸法として使えない理由。

use blitz_math::メートル;

use blitz_design::{MValueObject, M不変Data};

use crate::箱の寸法の項目;

/// @explain @purpose @contract 箱の寸法の生成Errorとは、箱の寸法Parameterが箱の寸法として使えない理由のことである。長さは0より大きく10000メートル以下である。軸ごとの分割数の範囲は、箱の分割数を作るときに検査する。
/// 長さの上限は、写した位置が単精度の範囲を超えないために置く。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum 箱の寸法の生成Error {
    /// @explain 長さが0以下か、10000メートルを超える。
    #[error("箱の{}は0メートルより大きく10000メートル以下にする(渡した値は{}メートル)", .項目.名前(), .長さ.値())]
    長さが範囲の外 {
        項目: 箱の寸法の項目,
        長さ: メートル,
    },
}

impl M不変Data for 箱の寸法の生成Error {}
impl MValueObject for 箱の寸法の生成Error {}
