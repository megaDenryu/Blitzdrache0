//! @explain @purpose @see 進行の操作。ゲームの進行段階の状態遷移が読む命令と、確定済みの操作入力からの解釈を所有する。
//!
//! キャンセルと決定が同じ刻みに届いたときはキャンセルするへ解釈する。終了確認で両方を受けて終了してしまうと、
//! キャンセルしたはずの操作でゲームが閉じるためである。参照: `_doc/設計/ゲーム制作アーキテクチャ.md`「判断6」。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data, M解釈関数};

use blitz_game::確定済みの操作入力;

/// @explain 進行段階を動かす命令。キャンセルするは終了確認を開くか閉じ、決定するは始めるか終了を決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 進行Command {
    キャンセルする,
    決定する,
    何もしない,
}

impl M不変Data for 進行Command {}
impl MCommand for 進行Command {}
impl MStateMachineCommandInput for 進行Command {}

impl 進行Command {
    /// @explain @contract キャンセルと決定を押した瞬間から進行の操作を導く。両方を押した刻みはキャンセルするである。
    pub fn from確定済みの操作入力(入力: &確定済みの操作入力) -> Self {
        let 押した瞬間の操作 = 入力.押した瞬間の操作();
        match (押した瞬間の操作.キャンセル操作を押した瞬間か(), 押した瞬間の操作.決定操作を押した瞬間か()) {
            (true, _) => Self::キャンセルする,
            (false, true) => Self::決定する,
            (false, false) => Self::何もしない,
        }
    }
}

// @explain from確定済みの操作入力 が解釈の役割(MUninterpretedInput から MCommand)を満たすことをコンパイラに検査させる。
const _: M解釈関数<確定済みの操作入力, 進行Command> = M解釈関数::new(進行Command::from確定済みの操作入力);
