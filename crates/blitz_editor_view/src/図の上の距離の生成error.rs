//! @explain 図の上の距離の生成Error: 渡した論理画素の長さが、図の上の距離として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// @proof @contract 図の上の距離の生成Errorとは、渡した論理画素の長さが、図の上の距離として使えない理由のことである。論理画素の長さは負でない有限の値であり、倍率で割った結果も有限でなければならない。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 図の上の距離の生成Error {
    /// @explain 論理画素の長さが、負か有限でないか、倍率で割った結果が有限でない。持つ値は渡した論理画素の長さである。
    #[error("論理画素の長さ {0} を図の上の距離にできない(負か有限でない、または倍率で割った結果が有限でない)")]
    不正な長さ(f64),
}

impl M不変Data for 図の上の距離の生成Error {}
impl MValueObject for 図の上の距離の生成Error {}
