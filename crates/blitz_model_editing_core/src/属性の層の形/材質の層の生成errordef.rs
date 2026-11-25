//! 材質の層の生成Error: 面の識別子と材質の識別子の対の列から、材質の層を作れない理由。

use blitz_design::{MValueObject, M不変Data};

/// 材質の層の生成Errorとは、渡した面の識別子と材質の識別子の対の列から、材質の層を作れない理由のことである。保存の形から読むときに返す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 材質の層の生成Error {
    /// 同じ面の識別子を、対の列に2回含んでいる。
    #[error("材質の層が、同じ面へ2回材質を割り当てている")]
    同じ面へ2回割り当てた,
}

impl M不変Data for 材質の層の生成Error {}
impl MValueObject for 材質の層の生成Error {}
