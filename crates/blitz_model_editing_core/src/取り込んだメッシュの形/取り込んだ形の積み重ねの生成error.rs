//! @explain 取り込んだ形の積み重ねの生成Error: 取り込んだメッシュに添えた面の角ごとの UV の列か面ごとの材質の列の長さが、メッシュと合わない理由。

use blitz_design::{MValueObject, M不変Data};

/// @explain 取り込んだ形の積み重ねの生成Errorとは、取り込んだメッシュから層の積み重ねを作るときに添えた列の長さが、メッシュの面の角の数か面の数と合わない理由のことである。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 取り込んだ形の積み重ねの生成Error {
    #[error("UV の数{uvの数}が、取り込んだメッシュの面の角の数{面の角の数}と違う")]
    UVの数が面の角の数と違う {
        uvの数: usize,
        面の角の数: usize,
    },
    #[error("材質の数{材質の数}が、取り込んだメッシュの面の数{面の数}と違う")]
    材質の数が面の数と違う {
        材質の数: usize,
        面の数: usize,
    },
}

impl M不変Data for 取り込んだ形の積み重ねの生成Error {}
impl MValueObject for 取り込んだ形の積み重ねの生成Error {}
