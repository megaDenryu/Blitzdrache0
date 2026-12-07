use super::ランチャーの表示行def::ランチャーの行の番号;
use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};

/// ランチャーの画面から層6へ求める操作。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ランチャーCommand {
    /// フォルダーを選び、新しくプロジェクトを作って登録する。
    新しく作る,
    /// 既存のフォルダーを選んで登録する。
    既存のフォルダーを追加,
    /// 行のプロジェクトを別プロセスのエディターで開く。開いている行は、新しく起動せず、開いているエディターを前に出す。
    開く(ランチャーの行の番号),
    /// 行の登録だけを消す。
    一覧から外す(ランチャーの行の番号),
    /// OSのファイルの画面で行のフォルダーを開く。
    フォルダーを開く(ランチャーの行の番号),
}
impl M不変Data for ランチャーCommand {}
impl MStateMachineCommandInput for ランチャーCommand {}
impl MCommand for ランチャーCommand {}
