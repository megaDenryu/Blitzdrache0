//! @proof 切った形の頂点を、組み立てた順で指す番号。
use super::鏡の面で切った頂点def::鏡の面で切った頂点;
use blitz_design::{MValueObject, M不変Data};

/// @proof 切った後の頂点番号とは、入力頂点と辺の切り口を並べた列に頂点を足したときの添字である。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct 切った後の頂点番号(usize);

impl M不変Data for 切った後の頂点番号 {}
impl MValueObject for 切った後の頂点番号 {}

impl 切った後の頂点番号 {
    pub(super) fn 列の要素<T>(self, 列: &[T]) -> &T {
        &列[self.0]
    }

    pub(super) fn 足す(列: &mut Vec<鏡の面で切った頂点>, 点: 鏡の面で切った頂点) -> Self {
        let 番号 = Self(列.len());
        列.push(点);
        番号
    }
}
