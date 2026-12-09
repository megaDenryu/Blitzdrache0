//! 進行の動きCommands: 章の動きと時間帯の動きを、同じ刻みに届いた命令として1つにそろえた組。

use blitz_design::{MCommandTuple, MStateMachineCommandInput, M不変Data};

use crate::{時間帯の動きCommand, 章の動きCommand};

/// 進行の動きCommandsとは、同じ刻みに届いた、章の動きの命令と時間帯の動きの命令の組のことである。
/// 章と時間帯は独立に動かせるので、2つの選択を1つの列挙へ掛け合わせず、組のまま持つ。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct 進行の動きCommands {
    章の動き: 章の動きCommand,
    時間帯の動き: 時間帯の動きCommand,
}

impl M不変Data for 進行の動きCommands {}
impl MStateMachineCommandInput for 進行の動きCommands {}
impl MCommandTuple for 進行の動きCommands {}

impl 進行の動きCommands {
    /// 章の動きと時間帯の動きから作る。
    pub fn new(章の動き: 章の動きCommand, 時間帯の動き: 時間帯の動きCommand) -> Self {
        Self { 章の動き, 時間帯の動き }
    }

    /// 章の動き。
    pub fn 章の動き(&self) -> 章の動きCommand {
        self.章の動き
    }

    /// 時間帯の動き。
    pub fn 時間帯の動き(&self) -> 時間帯の動きCommand {
        self.時間帯の動き
    }
}
