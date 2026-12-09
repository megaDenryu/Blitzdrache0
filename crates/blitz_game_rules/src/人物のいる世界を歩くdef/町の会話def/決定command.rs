//! 決定Command: 町の会話が決定を押されたときに受け取る命令。目の前に話しかけられる相手がいるかを運ぶ。
//! 参照: `_doc/設計/会話の台本の実行時の形とベイクの実装の設計.md`「判断6」

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};
use blitz_person::人物の識別子;

/// 決定Commandとは、決定を押したときに、目の前に話しかけられる相手がいるかを添えて町の会話へ渡す命令のことである。
/// 決定の意味は町の会話が決める。会話が開いていれば次の行へ進み(最後の行なら閉じ)、閉じていれば相手に話しかける。開いている間は相手を使わない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 決定Command {
    /// 目の前に、話しかけられる相手がいる。
    相手の前で決定する(人物の識別子),
    /// 目の前に、話しかけられる相手がいない。
    相手無しで決定する,
}

impl M不変Data for 決定Command {}
impl MCommand for 決定Command {}
impl MStateMachineCommandInput for 決定Command {}
