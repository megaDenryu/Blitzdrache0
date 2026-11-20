//! UVの位置の生成Error: 渡した成分が、UV の位置として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// UVの位置の生成Errorとは、渡した2つの成分(または動かした後の成分)が、UV の位置として使えない理由のことである。UV の位置は有限の2成分である。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum UVの位置の生成Error {
    /// u か v のどちらかが有限でない。
    #[error("UV の成分が有限でない: u={u}, v={v}")]
    有限でない成分 {
        /// 渡した u の成分。
        u: f32,
        /// 渡した v の成分。
        v: f32,
    },
    /// 倍精度の u か v のどちらかが、有限でないか、単精度に収まらない。
    #[error("UV の倍精度の成分が有限の単精度に収まらない: u={u}, v={v}")]
    単精度に収まらない成分 {
        /// 渡した倍精度の u の成分。
        u: f64,
        /// 渡した倍精度の v の成分。
        v: f64,
    },
}

impl M不変Data for UVの位置の生成Error {}
impl MValueObject for UVの位置の生成Error {}
