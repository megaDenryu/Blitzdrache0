//! @explain @see 骨の部分: 骨1本のうち、パネルが選んでいる部分(根の端・先の端・骨全体)。
//! 骨の線を押して選ぶとき、根か先の丸に当たればその端を、線に当たれば骨全体を選ぶ。選んだ部分は、骨を動かす取っ手の原点(端ならその位置、骨全体なら骨の中点)を決める。
//! 参照: `_doc/設計/モデル編集の道具の骨格とスキンウェイト/任務2aの設計.md` の決め2と契約5。

use blitz_design::{MValueObject, M不変Data};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 骨の部分 {
    根,
    先,
    骨全体,
}

impl M不変Data for 骨の部分 {}
impl MValueObject for 骨の部分 {}
