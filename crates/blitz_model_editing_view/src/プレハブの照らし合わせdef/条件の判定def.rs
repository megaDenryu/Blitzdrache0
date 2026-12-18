//! @explain @contract @see 条件の判定: 差し込み口に入れたプレハブの型が、差し込み口の条件(ゲームの物の trait)を満たすかの答え。型が trait を実装するかは、目録が答える1か所の問いを使う(設計書の決め3)。
//! 入れたプレハブが型を持たないときは満たさない。型が決められないときは、判定できない(材料が無いか、参照が閉路である)。
//! 参照: `_doc/設計/プレハブの公開パラメータの実装の設計.md` の決め3・決め4・決め8。

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::{ゲームの物のtraitの不変の識別子, 目録};
use blitz_prefab_editing_core::プレハブの型;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 条件の判定 {
    満たす,
    満たさない,
    判定できない,
}

impl M不変Data for 条件の判定 {}
impl MValueObject for 条件の判定 {}

impl 条件の判定 {
    pub(super) fn from型と条件(型: &プレハブの型, 目録: &目録, 条件: &ゲームの物のtraitの不変の識別子) -> Self {
        match 型 {
            プレハブの型::型を持つ(型の識別子) if 目録.型がtraitを実装するか(型の識別子, 条件) => Self::満たす,
            プレハブの型::型を持つ(_) | プレハブの型::型を持たない => Self::満たさない,
            プレハブの型::決められない(_) => Self::判定できない,
        }
    }
}
