//! 時間帯の動きCommand: 今の時間帯を、1つ戻すか、1つ進めるか、動かさないかの命令。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};

/// 時間帯の動きCommandとは、進行の時点の時間帯を、1つ戻すか、1つ進めるか、動かさないかを選ぶ命令のことである。
/// 時間帯は1日を回るので、最後の次は最初に、最初の前は最後になる(動かし方は `進行の定義::calc動かした時点` が決める)。時間帯を動かしても章は変わらない。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum 時間帯の動きCommand {
    /// 時間帯を1つ戻す。
    戻す,
    /// 時間帯を1つ進める。
    進める,
    /// 時間帯を動かさない。
    動かさない,
}

impl M不変Data for 時間帯の動きCommand {}
impl MCommand for 時間帯の動きCommand {}
impl MStateMachineCommandInput for 時間帯の動きCommand {}
