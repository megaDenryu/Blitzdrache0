//! UVの移動量の生成Error: 渡した成分が、UV の移動量として使えない理由。

use blitz_design::{MValueObject, M不変Data};

/// UVの移動量の生成Errorとは、渡した2つの成分が、UV の移動量として使えない理由のことである。UV の移動量は有限の2成分である。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum UVの移動量の生成Error {
    /// u か v のどちらかが有限でない。
    #[error("UV の移動量の成分が有限でない: u={u}, v={v}")]
    有限でない成分 {
        /// 渡した u の成分。
        u: f32,
        /// 渡した v の成分。
        v: f32,
    },
}

impl M不変Data for UVの移動量の生成Error {}
impl MValueObject for UVの移動量の生成Error {}
