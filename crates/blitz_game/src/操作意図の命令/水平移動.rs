//! @explain @contract @purpose 水平移動の操作。胴体の移動の状態遷移が命令の組(`胴体の移動Commands`)を通して読む、止まる・歩く・走るの命令と、確定済みの操作入力からの解釈を所有する。
//!
//! 解釈の関数(`from確定済みの操作入力`)は、倒していないときに走るを作らない。倒していない刻みに走る操作を押しても速さを掛ける向きが無く、止まると同じ動きになるためである。
//! 型はこれを保証しない。`水平移動Command::走る(前後左右の操作量::中立())` も作れる。
//! 前後と左右の両方を同時に押した軸は打ち消し合って中立になり、前後と左右とも中立なら止まるである。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data, M解釈関数};

use super::前後左右::前後左右の操作量;
use crate::操作軸::操作軸の倒し量;
use crate::確定済みの入力::確定済みの操作入力;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum 水平移動Command {
    止まる,
    歩く(前後左右の操作量),
    走る(前後左右の操作量),
}

impl M不変Data for 水平移動Command {}
impl MStateMachineCommandInput for 水平移動Command {}
impl MCommand for 水平移動Command {}

impl 水平移動Command {
    /// @explain 移動の4つの押下から前後左右の操作量を組み、前後と左右とも中立なら止まる、倒していて走る操作を押していれば走る、押していなければ歩くとする。
    pub fn from確定済みの操作入力(入力: &確定済みの操作入力) -> Self {
        let 押下が続く操作 = 入力.押下が続く操作();
        let 倒し量 = 前後左右の操作量::new(
            操作軸の倒し量::from押下の対(押下が続く操作.前へ進む操作を押しているか(), 押下が続く操作.後ろへ下がる操作を押しているか()),
            操作軸の倒し量::from押下の対(押下が続く操作.右へ寄る操作を押しているか(), 押下が続く操作.左へ寄る操作を押しているか()),
        );
        match (倒し量.中立か(), 押下が続く操作.走る操作を押しているか()) {
            (true, _) => Self::止まる,
            (false, true) => Self::走る(倒し量),
            (false, false) => Self::歩く(倒し量),
        }
    }

    /// @explain 倒している前後左右の操作量。止まるなら前後と左右とも中立である。
    pub fn 前後左右の操作量(&self) -> 前後左右の操作量 {
        match self {
            Self::止まる => 前後左右の操作量::中立(),
            Self::歩く(倒し量) | Self::走る(倒し量) => *倒し量,
        }
    }

    /// @explain 走るか。接地中の速さを歩く速さから走る速さへ変える。
    pub fn 走るか(&self) -> bool {
        match self {
            Self::走る(_) => true,
            Self::止まる | Self::歩く(_) => false,
        }
    }
}

// @explain from確定済みの操作入力 が解釈の役割(MUninterpretedInput から MCommand)を満たすことをコンパイラに確認させる。
const _: M解釈関数<確定済みの操作入力, 水平移動Command> = M解釈関数::new(水平移動Command::from確定済みの操作入力);
