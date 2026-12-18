//! @purpose @contract @see @explain 三角形の並び順: UV の三角形が、控えた形の全部の元の面を面の順に扇形に分けたときに並ぶ順。同じ距離の候補の優劣を決める基準である。
//! 動いた元の面だけで作った索引と、ドラッグ開始時の索引の2つを探すとき、三角形の通し番号は索引ごとの列の中の位置なので比べられない(動いた元の面の三角形の数が変わると、後ろの番号がずれる)。この値で比べると、どちらの索引でも、全部の元の面で索引を作り直したときの通し番号と同じ順になる。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断6(同じ距離なら通し番号の小さい三角形を採る)。

use blitz_design::{MValueObject, M不変Data};

/// @explain 三角形の並び順とは、控えた形の元の面の添字と、その面を最初の角から扇形に分けたときの、面の中の三角形の順の組のことである。元の面の添字を先に比べ、同じ面では扇に分けた順を比べる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in super::super) struct 三角形の並び順 {
    元の面の添字: usize,
    面の中の順: usize, // 扇の何番目の三角形か。面積がほぼ零で足さなかった三角形も数える
}

impl M不変Data for 三角形の並び順 {}
impl MValueObject for 三角形の並び順 {}

impl 三角形の並び順 {
    pub(super) fn from元の面の添字と面の中の順(元の面の添字: usize, 面の中の順: usize) -> Self {
        Self { 元の面の添字, 面の中の順 }
    }

    // @explain 三角形を分けた元の面の、控えた形の面の列の中の添字。
    pub(in super::super) fn 元の面の添字(self) -> usize {
        self.元の面の添字
    }
}
