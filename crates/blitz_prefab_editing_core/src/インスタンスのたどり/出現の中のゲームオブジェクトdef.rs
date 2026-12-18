//! @explain @purpose @contract @see 出現の中のゲームオブジェクト: 出現の木の中のゲームオブジェクト1つを指す値。ゲームオブジェクトの識別子はプレハブの中でだけ意味を持ち、同じプレハブが入れ子のあちこちに置かれるので、出現と組にして指す(設計書の契約1の2)。

use blitz_design::{MValueObject, M不変Data};

use super::出現の番号def::出現の番号;
use crate::ゲームオブジェクトの識別子;

/// @explain @contract 出現の中のゲームオブジェクトとは、出現の木の中で、出現1つと、その出現に置かれたプレハブの中のゲームオブジェクトの識別子の組で指すゲームオブジェクト1つのことである。値はその出現の木の中でだけ意味を持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct 出現の中のゲームオブジェクト {
    出現: 出現の番号,
    ゲームオブジェクト: ゲームオブジェクトの識別子,
}

impl M不変Data for 出現の中のゲームオブジェクト {}
impl MValueObject for 出現の中のゲームオブジェクト {}

impl 出現の中のゲームオブジェクト {
    pub const fn new(出現: 出現の番号, ゲームオブジェクト: ゲームオブジェクトの識別子) -> Self {
        Self { 出現, ゲームオブジェクト }
    }

    pub const fn 出現(&self) -> 出現の番号 {
        self.出現
    }

    /// @explain 出現に置かれたプレハブの中のゲームオブジェクトの識別子。
    pub const fn ゲームオブジェクト(&self) -> ゲームオブジェクトの識別子 {
        self.ゲームオブジェクト
    }
}
