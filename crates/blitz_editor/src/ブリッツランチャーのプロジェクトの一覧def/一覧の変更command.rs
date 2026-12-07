//! 一覧のファイルを読み直した直後の内容へ当てる、一覧の変更。

use super::登録したプロジェクトlistdef::登録したプロジェクトList;
use super::{一覧の操作Error, 最後に開いた時刻, 登録したプロジェクト};
use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};
use blitz_editor_core::絶対ディレクトリパス;

/// 一覧の変更Commandとは、一覧に当てる登録・解除・最後に開いた時刻の更新のどれかのことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 一覧の変更Command {
    /// 登録済みでなければ、今の時刻でフォルダーを登録する。
    登録する(絶対ディレクトリパス),
    /// 行だけを消す。フォルダーの中身は消さない。
    外す(絶対ディレクトリパス),
    /// 登録済みの行の最後に開いた時刻を今にする。
    最後に開いた時刻を今にする(絶対ディレクトリパス),
}
impl M不変Data for 一覧の変更Command {}
impl MStateMachineCommandInput for 一覧の変更Command {}
impl MCommand for 一覧の変更Command {}

impl 一覧の変更Command {
    pub(super) fn try_実行する(self, 行list: &mut 登録したプロジェクトList) -> Result<(), 一覧の操作Error> {
        match self {
            Self::登録する(フォルダー) => 行list.追加する(登録したプロジェクト::new(フォルダー, 最後に開いた時刻::try_new()?)),
            Self::外す(フォルダー) => 行list.外す(&フォルダー),
            Self::最後に開いた時刻を今にする(フォルダー) => 行list.try_最後に開いた時刻を今にする(&フォルダー)?,
        }
        Ok(())
    }
}
