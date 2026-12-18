//! @explain 変位を足した頂点の位置を有限な座標で表せない失敗。
use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("変位を足した頂点の位置が有限でない")]
pub(crate) struct 頂点の位置の計算Error;

impl M不変Data for 頂点の位置の計算Error {}
impl MValueObject for 頂点の位置の計算Error {}
