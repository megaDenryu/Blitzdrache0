//! @explain 島を置くマス: 投影した島を、UV の 0 から 1 の四角形を区切ったマス目のどのマスへ置くか。

use blitz_design::{MValueObject, M不変Data};

use super::投影の方向;

// @explain 島を置くマスとは、投影した島を置く、マス目の中の1つのマスのことである。方向ごとの1つ目の島は方向で決まるマスへ置き、同じ方向の2つ目以降の島は、続きのマスへ順に置く。
// 方向で決まるマスは、v の小さい行から、行0に +X・−X・+Y、行1に −Y・+Z・−Z である。続きのマスは、行2から列の順に並ぶ。行と列への変換は、マス目の大きさを知る `島の並べ方` が行う。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 島を置くマス {
    方向の初めのマス(投影の方向),
    続きのマス { 何番目: u32 },
}

impl M不変Data for 島を置くマス {}
impl MValueObject for 島を置くマス {}
