//! 頂点ごとの塗る量の生成Error: 渡した頂点と量の組の列から、頂点ごとの塗る量を作れない理由。

use blitz_design::{MValueObject, M不変Data};

use crate::頂点の識別子;

/// 頂点ごとの塗る量の生成Errorとは、渡した頂点と量の組の列から、頂点ごとの塗る量を作れない理由のことである。同じ頂点は1回だけ現れる。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 頂点ごとの塗る量の生成Error {
    /// 同じ頂点が2回現れた。
    #[error("頂点{頂点:?}の塗る量が2つある")]
    頂点が重なっている {
        /// 重なった頂点の識別子。
        頂点: 頂点の識別子,
    },
}

impl M不変Data for 頂点ごとの塗る量の生成Error {}
impl MValueObject for 頂点ごとの塗る量の生成Error {}
