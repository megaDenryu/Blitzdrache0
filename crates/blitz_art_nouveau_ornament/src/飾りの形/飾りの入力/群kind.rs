//! 群Kind。

use blitz_design::{MValueObject, M不変Data};

/// 群Kindとは、いくつかの項目を1つの輪郭にまとめた群の、輪郭の形の種類のことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 群Kind {
    /// 切り替えの群。両端の丸い横長の枠を、項目の境目の波打つ仕切りの線で区切る。
    切り替えの群,
    /// 再生の連結ボタン。真ん中の項目の丸い核の左右に、両側の項目の翼が首でつながる。項目は3つを前提にする。
    再生の連結ボタン,
}

impl M不変Data for 群Kind {}
impl MValueObject for 群Kind {}
