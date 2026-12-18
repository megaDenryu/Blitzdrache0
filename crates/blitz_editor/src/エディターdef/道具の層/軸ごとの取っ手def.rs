//! @explain @purpose @coupled 軸ごとの取っ手: x・y・z の3本の軸それぞれに、同じ操作の種類の取っ手を1つずつ並べた組と、その組を原点と視野から図形にする計算。
//! 頂点のギズモ(動かす)・モデルの骨格の道具のギズモ(動かす)・試しの姿勢の道具の輪(回す)が、同じ3本の軸の取っ手の図形の作り方を使うため、この1か所に置く。操作の種類だけが、使う道具ごとに違う。
//! 図形は、層4の `ギズモの図形`(投影した折れ線から線と当たりを作る)である。つかむ・動かす・放すの入力は、使う道具が受ける。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::座標軸;
use blitz_editor_view::{ギズモの取っ手, ギズモの図形, ギズモの操作Kind, 倍精度の位置};
use blitz_math::ワールド;

use crate::シーンビューdef::シーンビューの視野;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) struct 軸ごとの取っ手 {
    操作の種類: ギズモの操作Kind,
}

impl M不変Data for 軸ごとの取っ手 {}
impl MValueObject for 軸ごとの取っ手 {}

impl 軸ごとの取っ手 {
    pub(in super::super) fn from操作の種類(操作の種類: ギズモの操作Kind) -> Self {
        Self { 操作の種類 }
    }

    /// @explain 3本の軸の取っ手のギズモの図形を、ワールドの位置の原点で、視野の投影と論理画素あたりの物理画素数から作る。投影か論理画素あたりの物理画素数が決まらないか、原点が映らなければ None を返す。
    pub(in super::super) fn calcギズモの図形(&self, 原点: 倍精度の位置<ワールド>, 視野: &シーンビューの視野) -> Option<ギズモの図形> {
        let 取っ手list = [座標軸::X, 座標軸::Y, 座標軸::Z].map(|軸| ギズモの取っ手::new(self.操作の種類, 軸));
        let 投影と論理画素あたりの物理画素数 = 視野.calc投影と論理画素あたりの物理画素数()?;
        ギズモの図形::from原点と取っ手list(投影と論理画素あたりの物理画素数.投影(), 投影と論理画素あたりの物理画素数.論理画素あたりの物理画素数(), 原点, &取っ手list)
    }
}
