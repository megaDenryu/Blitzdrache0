//! 型の範囲の割り当て: プレハブの木の各ゲームオブジェクトが、どのゲームの物の型の範囲に入るかと、各型の範囲の中身(範囲の中のコンポーネントの数と、直接入れ子になった型)を、木の1回の走査で求めた値。
//! 型の範囲とは、ゲームの物の型を持つゲームオブジェクト自身から、次にゲームの物の型を持つゲームオブジェクトに突き当たるまでの範囲のことである(判断11の2。整理用ゲームオブジェクトは型を持てず、範囲を区切らない)。範囲は型を持つゲームオブジェクト自身を含み、突き当たった次の型を持つゲームオブジェクトは含まない。
//! 型の範囲は木の形と、型を受け継いだインスタンスだけで決まり、目録を読まない。型が目録に無くても、型を持つなら範囲を区切る。型を受け継いだインスタンスは、型を持つゲームオブジェクトとして、子を持たない範囲を始める(設計書の決め8)。
//! 参照: `_doc/設計/パーツとゲームの物の木.md` の判断11。

use std::collections::BTreeMap;

use blitz_design::{MValueObject, M不変Data};
use blitz_game_catalog::ゲームの物の型の不変の識別子;
use blitz_prefab_editing_core::{ゲームオブジェクト, ゲームオブジェクトの木, ゲームオブジェクトの識別子, コンポーネントKind};

use super::型の範囲の中身def::型の範囲の中身;
use super::型の範囲の始まりdef::型の範囲の始まり;
use super::型を受け継いだインスタンスmap::型を受け継いだインスタンスMap;

/// 型の範囲の割り当てとは、木の各ゲームオブジェクトが入る型の範囲の持ち主(型を持つ自分か、いちばん近い型を持つ祖先)と、型を持つゲームオブジェクトごとの型の範囲の中身の組のことである。
#[derive(Debug, Clone, PartialEq)]
pub(super) struct 型の範囲の割り当て {
    持ち主map: BTreeMap<ゲームオブジェクトの識別子, ゲームオブジェクトの識別子>,     // どの型の範囲にも入らないゲームオブジェクトは載せない
    持ち主ごとの範囲の中身map: BTreeMap<ゲームオブジェクトの識別子, 型の範囲の中身>, // 鍵は範囲の持ち主(型を持つゲームオブジェクト)
    型の範囲の始まりmap: BTreeMap<ゲームオブジェクトの識別子, 型の範囲の始まり>,
}

impl M不変Data for 型の範囲の割り当て {}
impl MValueObject for 型の範囲の割り当て {}

impl 型の範囲の割り当て {
    /// 木を根から先行順にたどって、各ゲームオブジェクトの型の範囲の持ち主を決める。
    pub(super) fn from木と受け継いだ型(木: &ゲームオブジェクトの木, 型を受け継いだインスタンスmap: &型を受け継いだインスタンスMap) -> Self {
        let mut 持ち主map = BTreeMap::new();
        let mut 型の範囲の始まりmap = BTreeMap::new();
        let mut 持ち主ごとのコンポーネントの数map: BTreeMap<ゲームオブジェクトの識別子, BTreeMap<コンポーネントKind, usize>> = BTreeMap::new();
        let mut 持ち主ごとの入れ子の型map: BTreeMap<ゲームオブジェクトの識別子, Vec<ゲームの物の型の不変の識別子>> = BTreeMap::new();
        let mut スタック = vec![(ゲームオブジェクトの識別子::根, None)];
        while let Some((識別子, 親の持ち主)) = スタック.pop() {
            let 対象 = 木.findゲームオブジェクト(識別子);
            let transform付き = 対象.and_then(ゲームオブジェクト::find_transform付き);
            let 自分の型 = 対象.and_then(|物| 型を受け継いだインスタンスmap.findゲームの物の型(識別子, 物));
            let 持ち主 = if 自分の型.is_some() { Some(識別子) } else { 親の持ち主 };
            if let Some(持ち主) = 持ち主 {
                持ち主map.insert(識別子, 持ち主);
                let 数map = 持ち主ごとのコンポーネントの数map.entry(持ち主).or_default();
                for コンポーネント in transform付き.into_iter().flat_map(|transform付き| transform付き.コンポーネントlist().コンポーネントlist()) {
                    *数map.entry(コンポーネント.種類()).or_default() += 1;
                }
            }
            if let Some(型) = 自分の型 {
                型の範囲の始まりmap.insert(識別子, 型の範囲の始まり::from識別子と型と外側の持ち主(識別子, 型.clone(), 親の持ち主));
                if let Some(親の持ち主) = 親の持ち主 {
                    持ち主ごとの入れ子の型map.entry(親の持ち主).or_default().push(型.clone());
                }
            }
            スタック.extend(木.find子list(識別子).into_iter().flatten().map(|子| (*子, 持ち主)));
        }
        let 持ち主ごとの範囲の中身map = 持ち主ごとのコンポーネントの数map
            .into_iter()
            .map(|(持ち主, 数map)| (持ち主, 型の範囲の中身::fromコンポーネントの数と入れ子の型(数map, 持ち主ごとの入れ子の型map.remove(&持ち主).unwrap_or_default())))
            .collect();
        Self {
            持ち主map,
            持ち主ごとの範囲の中身map,
            型の範囲の始まりmap,
        }
    }

    /// ゲームオブジェクトが入る型の範囲の持ち主。どの型の範囲にも入らなければ無い。
    pub(super) fn 持ち主(&self, 識別子: ゲームオブジェクトの識別子) -> Option<ゲームオブジェクトの識別子> {
        self.持ち主map.get(&識別子).copied()
    }

    /// 型を持つゲームオブジェクト(範囲の持ち主)の、型の範囲の中身。型を持たなければ無い。
    pub(super) fn 範囲の中身(&self, 持ち主: ゲームオブジェクトの識別子) -> Option<&型の範囲の中身> {
        self.持ち主ごとの範囲の中身map.get(&持ち主)
    }

    /// ゲームオブジェクトの識別子から型の範囲の始まりを検索できる表を、照らし合わせの結果へ渡す。
    pub(super) fn into型の範囲の始まりmap(self) -> BTreeMap<ゲームオブジェクトの識別子, 型の範囲の始まり> {
        self.型の範囲の始まりmap
    }
}
