//! 割合を付けた番号Listの生成Error: 渡した番号と重みの組が、割合を付けた番号Listとして使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// 割合を付けた番号Listの生成Errorとは、渡した番号と重みの組が、割合を付けた番号Listとして使えない理由のことである。組は2つ以上で、重みはどれも 0 より大きい有限の実数である。
#[derive(Debug, Clone, Copy, PartialEq, thiserror::Error)]
pub enum 割合を付けた番号Listの生成Error {
    /// 組が2つに満たない。1つなら割合は 1 で決まり、写す引き継ぎで表せる。
    #[error("割合で混ぜる番号は2つ以上にする(渡した組は{個数}つ)")]
    組が2つに満たない {
        /// 渡した組の数。
        個数: usize,
    },
    /// 重みが、0 以下か有限でない。
    #[error("割合で混ぜる重みは0より大きい有限の実数にする(渡した値は{重み})")]
    重みが正の有限の数でない {
        /// 渡した重み。
        重み: f32,
    },
}

impl M不変Data for 割合を付けた番号Listの生成Error {}
impl MValueObject for 割合を付けた番号Listの生成Error {}
