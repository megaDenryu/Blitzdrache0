//! 取り消しとやり直しの返事。取り消せる(やり直せる)項目が無いことは失敗でなく、何も変えなかったという返事である。

use blitz_design::{MValueObject, M不変Data};
use serde::{Deserialize, Serialize};

use crate::基準と保存の状態;

/// 取り消しとやり直しの返事とは、取り消しかやり直しを1回行えたか、行える項目が無かったかと、その後の基準と保存の状態のことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "結果")]
pub enum 取り消しとやり直しの返事 {
    /// 1回行い、版が1つ進んだ。
    済んだ(基準と保存の状態),
    /// 行える項目が無く、何も変えなかった。
    項目が無い(基準と保存の状態),
}

impl M不変Data for 取り消しとやり直しの返事 {}
impl MValueObject for 取り消しとやり直しの返事 {}

impl 取り消しとやり直しの返事 {
    pub(crate) fn from済んだか(済んだか: bool, 今: 基準と保存の状態) -> Self {
        if 済んだか { Self::済んだ(今) } else { Self::項目が無い(今) }
    }

    /// 取り消しかやり直しを1回行えたか。
    pub fn 済んだか(&self) -> bool {
        matches!(self, Self::済んだ(_))
    }

    /// 返事の後の基準と保存の状態。
    pub fn 基準と保存の状態(&self) -> &基準と保存の状態 {
        match self {
            Self::済んだ(今) | Self::項目が無い(今) => 今,
        }
    }
}
