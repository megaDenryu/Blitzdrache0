//! @proof 面取りの角の網の三角形の向き: 面取りの角の網の面が、三角形の格子の上向きの三角形か下向きの三角形か。

use blitz_design::{MValueObject, M不変Data};

/// @proof @explain 面取りの角の網の三角形の向きとは、3本の辺が集まる角を三角形の格子でふさぐときの、格子の三角形1つの向き(上向きか下向きか)のことである。
/// 格子の1目盛りの平行四辺形 (i, j)・(i+1, j)・(i+1, j+1)・(i, j+1) は、対角線 (i+1, j)・(i, j+1) で2つの三角形に分かれる。(i, j) を含む側が上向きであり、(i+1, j+1) を含む側が下向きである。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum 面取りの角の網の三角形の向き {
    /// @proof 上向き。平行四辺形の (i, j)・(i+1, j)・(i, j+1) を結ぶ三角形である。
    上向き,
    /// @proof 下向き。平行四辺形の (i+1, j)・(i+1, j+1)・(i, j+1) を結ぶ三角形である。
    下向き,
}

impl M不変Data for 面取りの角の網の三角形の向き {}
impl MValueObject for 面取りの角の網の三角形の向き {}
