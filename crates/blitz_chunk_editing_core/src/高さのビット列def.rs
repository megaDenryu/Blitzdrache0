//! 高さのビット列: 高さ場の格子点の高さを、格子点の並び順で単精度のビット列として並べた値。
//!
//! 高さを浮動小数点の値でなくビット列で比べるのは、取り消しとやり直しと保存して開き直すことが高さを1ビットも変えないという約束を、丸めの許容なしに確かめるためである。

use blitz_design::{MValueObject, M不変Data};

/// 高さのビット列とは、高さ場の格子点の高さを、格子点の並び順で単精度のビット列として並べたもののことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 高さのビット列 {
    ビットlist: Vec<u32>,
}

impl M不変Data for 高さのビット列 {}
impl MValueObject for 高さのビット列 {}

impl 高さのビット列 {
    pub(crate) fn new(ビットlist: Vec<u32>) -> Self {
        Self { ビットlist }
    }

    /// 格子点の並び順のビットlist。
    pub fn ビットlist(&self) -> &[u32] {
        &self.ビットlist
    }
}
