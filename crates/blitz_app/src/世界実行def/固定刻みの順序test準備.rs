//! 試験の準備: 固定刻みの順序を観測するためだけの試験用のゲーム。`ゲームの規則`を実装し、呼ばれた処理を共有の記録へ順に書く。
//! 周期は2つあり、宣言の並びを間隔の昇順にしない。並びを逆に回す書き換えと、間隔の順に回す書き換えを、記録の並びの違いで見分けるためである。
//! 物理の前の処理は呼ばれるたびに違う値を物理の後へ渡し、物理の後が受けた値と突き合わせられるようにする。

use std::cell::RefCell;
use std::rc::Rc;

use blitz_engine::高さ場::高さ場の読み口;
use blitz_game::移動の観測結果;

use super::contract::{ゲーム進行の要約, 世界の形を尋ねる口の実装Error, 刻み結果};
use super::game::刻み境界で確定したプレイヤー;
use super::ゲームの規則;
use super::ゲームの規則def::{この刻み, ゲームの周期, ゲームの描画への供給, 周期の宣言, 周期の間隔, 物理の前の結果, 物理の結果, 物理への要求List};
use super::観測の記録::移動の観測の要約;
use crate::app::固定刻みの番号;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 試験の周期Kind {
    三刻みに一度,
    二刻みに一度,
}

impl ゲームの周期 for 試験の周期Kind {
    const 宣言の並び: &'static [周期の宣言<Self>] = &[周期の宣言::new(Self::三刻みに一度, 周期の間隔::from刻みの本数(3)), 周期の宣言::new(Self::二刻みに一度, 周期の間隔::from刻みの本数(2))];
}

/// 試験のゲームが呼ばれた処理。物理の後は、物理の前から受け取った値を持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum 呼ばれた処理 {
    周期(試験の周期Kind),
    物理の前,
    物理の後(u64),
}

pub(super) type 呼ばれた処理の記録 = Rc<RefCell<Vec<呼ばれた処理>>>;

pub(super) struct 順序の試験のゲーム {
    記録: 呼ばれた処理の記録,
    物理の前を呼んだ回数: u64,
}

impl 順序の試験のゲーム {
    pub(super) fn new(記録: 呼ばれた処理の記録) -> Self {
        Self { 記録, 物理の前を呼んだ回数: 0 }
    }
}

/// 物理の前の処理が呼ばれた通し番号から決まる、物理の後へ渡す値。
pub(super) fn 物理の前が渡す値(通し番号: u64) -> u64 {
    100 + 通し番号
}

impl ゲームの規則 for 順序の試験のゲーム {
    type 周期 = 試験の周期Kind;
    type 物理の後へ渡す値 = u64;

    fn ゲームを遊ぶか(&self) -> bool {
        true
    }

    fn step周期(&mut self, 周期: 試験の周期Kind, _刻み: &この刻み<'_>) {
        self.記録.borrow_mut().push(呼ばれた処理::周期(周期));
    }

    fn try_step物理の前(&mut self, _刻み: &この刻み<'_>, _物理への要求: &mut 物理への要求List) -> Result<物理の前の結果<u64>, 世界の形を尋ねる口の実装Error> {
        self.記録.borrow_mut().push(呼ばれた処理::物理の前);
        let 渡す値 = 物理の前が渡す値(self.物理の前を呼んだ回数);
        self.物理の前を呼んだ回数 += 1;
        Ok(物理の前の結果::new(渡す値, 移動の観測結果::移動を行わなかった刻み()))
    }

    fn step物理の後(&mut self, 渡す値: u64, _刻み: &この刻み<'_>, _物理の結果: 物理の結果) -> 刻み結果 {
        self.記録.borrow_mut().push(呼ばれた処理::物理の後(渡す値));
        刻み結果::続ける
    }

    fn 刻み境界で確定したプレイヤー(&self) -> Option<刻み境界で確定したプレイヤー> {
        None
    }

    fn to描画への供給(&self) -> ゲームの描画への供給 {
        ゲームの描画への供給::new(None, None)
    }

    fn 高さ場の地表へ置き直す(&mut self, _読み口: &高さ場の読み口) {}

    fn to進行の要約(&self, _移動の観測: 移動の観測の要約, _終了時の固定刻みの番号: 固定刻みの番号) -> Option<ゲーム進行の要約> {
        None
    }
}
