//! @explain @purpose 経路の開閉と旅行者の歩行の状態遷移(`経路の開閉と旅行者の歩行の状態::try_経路の開閉と旅行者の歩行を1回更新する`)が受け取る命令の組と規則と、返す出来事。
//! 状態遷移の本体と分けるのは、本体が状態と1刻みの手順を持ち、こちらが状態遷移の外から入り外へ出る値の形だけを持つためである(`区域の中の移動の型.rs` と同じ分け方)。

use blitz_design::{MCommandTuple, MModelEvent, MStateMachineCommandInput, MStateMachineReadOnlyInput, MValueObject, M不変Data};

use crate::地点と経路::開閉の出来事::経路の開閉Event;
use crate::地点と経路::開閉の命令::経路の開閉Command;
use crate::地点と経路::開閉の規則::経路の開閉の規則;
use crate::旅行者::{旅行者Event, 旅行者の意図Command, 歩行の規則};

/// @explain @purpose 1刻みに与える入力。開閉の命令(出来事から作られる)と、旅行者の意図である。2つの `MCommand` だけを並べた構造体であるため、`MParameter` でなく `MCommandTuple` を名乗る。
#[derive(Debug, Clone, PartialEq)]
pub struct 経路の開閉と旅行者の歩行の更新Commands {
    開閉の命令: 経路の開閉Command,
    旅行者の意図: 旅行者の意図Command,
}

impl M不変Data for 経路の開閉と旅行者の歩行の更新Commands {}
impl MStateMachineCommandInput for 経路の開閉と旅行者の歩行の更新Commands {}
impl MCommandTuple for 経路の開閉と旅行者の歩行の更新Commands {}
impl MValueObject for 経路の開閉と旅行者の歩行の更新Commands {}

impl 経路の開閉と旅行者の歩行の更新Commands {
    pub fn new(開閉の命令: 経路の開閉Command, 旅行者の意図: 旅行者の意図Command) -> Self {
        Self { 開閉の命令, 旅行者の意図 }
    }

    pub fn 開閉の命令(&self) -> &経路の開閉Command {
        &self.開閉の命令
    }

    pub fn 旅行者の意図(&self) -> 旅行者の意図Command {
        self.旅行者の意図
    }
}

/// @explain @purpose 経路の開閉と旅行者の歩行の状態遷移へ読み取り専用で与える規則。地図を共有する開閉の規則と、旅行者の身体の歩行の規則である。
/// 歩行の状態遷移の空間制約(いま通れる通り口)は、状態の経路の開閉から刻みごとに組むため、この規則に持たない。組むとき地図は `Arc` で共有され、複製されない。
#[derive(Clone)]
pub struct 経路の開閉と旅行者の歩行の規則 {
    開閉の規則: 経路の開閉の規則,
    身体: 歩行の規則,
}

impl M不変Data for 経路の開閉と旅行者の歩行の規則 {}
impl MStateMachineReadOnlyInput for 経路の開閉と旅行者の歩行の規則 {}

impl 経路の開閉と旅行者の歩行の規則 {
    pub fn new(開閉の規則: 経路の開閉の規則, 身体: 歩行の規則) -> Self {
        Self { 開閉の規則, 身体 }
    }

    pub fn 開閉の規則(&self) -> &経路の開閉の規則 {
        &self.開閉の規則
    }

    pub fn 身体(&self) -> &歩行の規則 {
        &self.身体
    }
}

/// @explain @contract @see 経路の開閉と旅行者の歩行の1刻みで成立した事実。開閉の状態遷移の出来事と歩行の状態遷移の出来事である。
/// 2つの状態遷移はどちらも失敗しないため、片方が進まなかったことを表す出来事は無い(設計オントロジー 3.5.9)。
#[derive(Debug, Clone, PartialEq)]
pub enum 経路の開閉と旅行者の歩行Event {
    開閉の出来事(経路の開閉Event),
    旅行者の出来事(旅行者Event),
}

impl M不変Data for 経路の開閉と旅行者の歩行Event {}
impl MModelEvent for 経路の開閉と旅行者の歩行Event {}
