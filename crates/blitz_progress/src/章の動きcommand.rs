//! 章の動きCommand: 今の章を、1つ戻すか、1つ進めるか、動かさないかの命令。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};

/// 章の動きCommandとは、進行の時点の章を、1つ戻すか、1つ進めるか、動かさないかを選ぶ命令のことである。
/// 章は物語の順に並ぶので、最後の次へ進めず、最初の前へ戻せない(端で止まる。動かし方は `進行の定義::calc動かした時点` が決める)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 章の動きCommand {
    /// 章を1つ戻す。
    戻す,
    /// 章を1つ進める。
    進める,
    /// 章を動かさない。
    動かさない,
}

impl M不変Data for 章の動きCommand {}
impl MCommand for 章の動きCommand {}
impl MStateMachineCommandInput for 章の動きCommand {}
