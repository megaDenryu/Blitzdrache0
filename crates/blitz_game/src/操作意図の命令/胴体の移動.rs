//! 胴体の移動の命令の組。胴体の移動の状態遷移が1刻みにコマンドの位置で受け取る、同じ刻みに届いた2つの命令(水平移動の操作とジャンプの操作)の全体を所有する。
//!
//! 2つの命令を1つの列挙の選択肢へ掛け合わせず(ジャンプせずに動く・ジャンプして動く)、命令ごとの `MCommand` をフィールドに並べた `MCommandTuple` にするのは、
//! 2026-09-28 のオーナー裁定による。水平の動きとジャンプするかは独立な2つの選択であり、選択肢へ展開すると、選択が増えるたびに選択肢が掛け算で増え、
//! 各命令を確定済みの操作入力から導く解釈を `M解釈関数` と宣言できなくなるためである。
//! 組は解釈しない。各命令の解釈が済んだ値を並べるだけであり、確定済みの操作入力から組むときも命令ごとの解釈を呼ぶ。

use blitz_design::{MCommandTuple, MStateMachineCommandInput, M不変Data};

use super::ジャンプ::ジャンプCommand;
use super::水平移動::水平移動Command;
use crate::確定済みの入力::確定済みの操作入力;

/// 胴体を1刻みにどう動かすかの、同じ刻みに届いた命令の全体。水平にどう動くかと、ジャンプするかを持つ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct 胴体の移動Commands {
    水平移動の操作: 水平移動Command,
    ジャンプの操作: ジャンプCommand,
}

impl M不変Data for 胴体の移動Commands {}
impl MStateMachineCommandInput for 胴体の移動Commands {}
impl MCommandTuple for 胴体の移動Commands {}

impl 胴体の移動Commands {
    pub fn new(水平移動の操作: 水平移動Command, ジャンプの操作: ジャンプCommand) -> Self {
        Self { 水平移動の操作, ジャンプの操作 }
    }

    /// 何も操作しなかった刻みの命令の組。止まったままジャンプしない。
    pub fn 何もしない() -> Self {
        Self::new(水平移動Command::止まる, ジャンプCommand::ジャンプしない)
    }

    /// 確定済みの操作入力を、命令ごとの解釈で読み替えて組にする。
    pub fn from確定済みの操作入力(入力: &確定済みの操作入力) -> Self {
        Self::new(水平移動Command::from確定済みの操作入力(入力), ジャンプCommand::from確定済みの操作入力(入力))
    }

    pub fn 水平移動command(&self) -> 水平移動Command {
        self.水平移動の操作
    }

    pub fn ジャンプの操作(&self) -> ジャンプCommand {
        self.ジャンプの操作
    }
}
