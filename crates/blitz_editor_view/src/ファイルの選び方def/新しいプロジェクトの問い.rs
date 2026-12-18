// @explain フォルダーと選び方から、目印を新しく作る承認だけを返す工程。ファイルの入出力は層6が行う。
use super::ファイルの選び方;
use crate::画面の文;
use blitz_editor_core::絶対ディレクトリパス;
use rfd::{MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};

impl ファイルの選び方 {
    /// @explain 目印の無いフォルダーを新しいプロジェクトにするか、はい・いいえで聞く。閉じた場合も承認しない。
    pub fn 新しいプロジェクトにするか聞く(&self, フォルダー: &絶対ディレクトリパス) -> bool {
        match self {
            Self::OS標準の画面で選ぶ => matches!(
                MessageDialog::new()
                    .set_level(MessageLevel::Info)
                    .set_title("ブリッツランチャー")
                    .set_description(画面の文!("「", 画面の文::fromフォルダーの名前(フォルダー), "」を新しいプロジェクトにしますか？").as表示する文字())
                    .set_buttons(MessageButtons::YesNo)
                    .show(),
                MessageDialogResult::Yes
            ),
            Self::ダイアログへの決め打ちの答えを使う(_) => false,
        }
    }
}
