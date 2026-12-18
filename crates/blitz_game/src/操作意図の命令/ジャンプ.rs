//! @explain @contract ジャンプの操作。胴体の移動の状態遷移が命令の組(`胴体の移動Commands`)を通して読む、ジャンプするかしないかの命令と、確定済みの操作入力からの解釈を所有する。
//! ジャンプするは押した瞬間の操作であり、接地中の刻みにだけ意味を持つ。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data, M解釈関数};

use crate::確定済みの入力::確定済みの操作入力;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ジャンプCommand {
    ジャンプする,
    ジャンプしない,
}

impl M不変Data for ジャンプCommand {}
impl MStateMachineCommandInput for ジャンプCommand {}
impl MCommand for ジャンプCommand {}

impl ジャンプCommand {
    /// @explain ジャンプを押した瞬間ならジャンプする、そうでなければジャンプしないである。
    pub fn from確定済みの操作入力(入力: &確定済みの操作入力) -> Self {
        if 入力.押した瞬間の操作().ジャンプ操作を押した瞬間か() {
            Self::ジャンプする
        } else {
            Self::ジャンプしない
        }
    }

    /// @explain ジャンプするか。接地中の刻みに初速を入れるかを決める。
    pub fn ジャンプするか(&self) -> bool {
        match self {
            Self::ジャンプする => true,
            Self::ジャンプしない => false,
        }
    }
}

// @explain from確定済みの操作入力 が解釈の役割(MUninterpretedInput から MCommand)を満たすことをコンパイラに確認させる。
const _: M解釈関数<確定済みの操作入力, ジャンプCommand> = M解釈関数::new(ジャンプCommand::from確定済みの操作入力);
