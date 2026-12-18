//! @explain 寄せる距離を作れない理由。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::メートル;

#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 寄せる距離の生成Error {
    /// @purpose 0以下や無限では寄せたあとに映す大きさが定まらない。
    #[error("寄せる距離{}メートルが有限の正の長さでない", .長さ.値())]
    有限の正の長さでない {
        長さ: メートル,
    },
}

impl M不変Data for 寄せる距離の生成Error {}
impl MValueObject for 寄せる距離の生成Error {}
