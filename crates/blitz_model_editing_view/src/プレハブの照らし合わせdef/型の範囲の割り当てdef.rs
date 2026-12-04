//! 型の範囲の割り当て: プレハブの木の各ゲームオブジェクトが、どのゲームの物の型の範囲に入るかと、各型の範囲に直接入れ子になった型を持つゲームオブジェクトを、木の1回の走査で求めた値。
//! 型の範囲とは、ゲームの物の型を持つゲームオブジェクト自身から、次にゲームの物の型を持つゲームオブジェクトに突き当たるまでの範囲のことである(判断11の2。整理用ゲームオブジェクトは型を持てず、範囲を区切らない)。範囲は型を持つゲームオブジェクト自身を含み、突き当たった次の型を持つゲームオブジェクトは含まない。
//! 型の範囲は木の形だけで決まり、目録を読まない。型が目録に無くても、型を持つなら範囲を区切る。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断11。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_prefab_editing_core::{ゲームオブジェクト, ゲームオブジェクトの木, ゲームオブジェクトの識別子};

/// 型の範囲の割り当てとは、木の各ゲームオブジェクトが入る型の範囲の持ち主(型を持つ自分か、いちばん近い型を持つ祖先)と、型を持つゲームオブジェクトごとの、範囲に直接入れ子になった型を持つゲームオブジェクトの組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 型の範囲の割り当て {
    持ち主map: BTreeMap<ゲームオブジェクトの識別子, ゲームオブジェクトの識別子>,                              // どの型の範囲にも入らないゲームオブジェクトは載せない
    持ち主ごとの入れ子の型付きlistmap: BTreeMap<ゲームオブジェクトの識別子, Vec<ゲームオブジェクトの識別子>>, // 鍵は範囲の持ち主
}

impl M不変Data for 型の範囲の割り当て {}
impl MValueObject for 型の範囲の割り当て {}

impl 型の範囲の割り当て {
    /// 木を根から先行順にたどって、各ゲームオブジェクトの型の範囲の持ち主を決める。
    pub(super) fn from木(木: &ゲームオブジェクトの木) -> Self {
        let mut 持ち主map = BTreeMap::new();
        let mut 持ち主ごとの入れ子の型付きlistmap: BTreeMap<ゲームオブジェクトの識別子, Vec<ゲームオブジェクトの識別子>> = BTreeMap::new();
        let mut 積み = vec![(ゲームオブジェクトの識別子::根, None)];
        while let Some((識別子, 親の持ち主)) = 積み.pop() {
            let 型を持つか = 木
                .findゲームオブジェクト(識別子)
                .and_then(ゲームオブジェクト::find_transform付き)
                .is_some_and(|transform付き| transform付き.ゲームの物の型の結び().型().is_some());
            let 持ち主 = if 型を持つか { Some(識別子) } else { 親の持ち主 };
            if let Some(持ち主) = 持ち主 {
                持ち主map.insert(識別子, 持ち主);
            }
            if 型を持つか && let Some(親の持ち主) = 親の持ち主 {
                持ち主ごとの入れ子の型付きlistmap.entry(親の持ち主).or_default().push(識別子);
            }
            積み.extend(木.find子list(識別子).into_iter().flatten().map(|子| (*子, 持ち主)));
        }
        Self {
            持ち主map, 持ち主ごとの入れ子の型付きlistmap
        }
    }

    /// ゲームオブジェクトが入る型の範囲の持ち主。どの型の範囲にも入らなければ無い。
    pub(super) fn 持ち主(&self, 識別子: ゲームオブジェクトの識別子) -> Option<ゲームオブジェクトの識別子> {
        self.持ち主map.get(&識別子).copied()
    }

    /// 型の範囲の持ち主の範囲に、直接入れ子になった型を持つゲームオブジェクト。
    pub(super) fn 入れ子の型付きlist(&self, 持ち主: ゲームオブジェクトの識別子) -> &[ゲームオブジェクトの識別子] {
        self.持ち主ごとの入れ子の型付きlistmap.get(&持ち主).map(Vec::as_slice).unwrap_or_default()
    }
}
