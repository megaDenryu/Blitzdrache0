//! 材質の層の生成Error: 面の識別子と材質の識別子の組の列から、材質の層を作れない理由。

use blitz_design::{MValueObject, M不変Data};

/// 材質の層の生成Errorとは、渡された割り当ての列(面の識別子と材質の識別子の組の列)から、材質の層を作れない理由のことである。保存の形から読み込むときに返す。
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum 材質の層の生成Error {
    /// 渡された割り当ての列に、同じ面の識別子が2回以上含まれている。
    #[error("材質の層が、同じ面へ2回材質を割り当てている")]
    同じ面へ2回割り当てた,
}

impl M不変Data for 材質の層の生成Error {}
impl MValueObject for 材質の層の生成Error {}
