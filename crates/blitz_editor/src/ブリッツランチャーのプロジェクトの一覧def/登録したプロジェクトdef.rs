//! 一覧の1行。名前は持たず、フォルダーと最後に開いた時刻だけを持つ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::絶対ディレクトリパス;
use super::最後に開いた時刻;

/// 登録したプロジェクトとは、一覧の1行にあるフォルダーと最後に開いた時刻の組のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct 登録したプロジェクト {
    フォルダー: 絶対ディレクトリパス,
    最後に開いた時刻: 最後に開いた時刻,
}

impl M不変Data for 登録したプロジェクト {}
impl MValueObject for 登録したプロジェクト {}

impl 登録したプロジェクト {
    pub(super) fn new(フォルダー: 絶対ディレクトリパス, 最後に開いた時刻: 最後に開いた時刻) -> Self {
        Self { フォルダー, 最後に開いた時刻 }
    }

    pub(crate) fn フォルダー(&self) -> &絶対ディレクトリパス {
        &self.フォルダー
    }

    pub(crate) fn 最後に開いた時刻(&self) -> 最後に開いた時刻 {
        self.最後に開いた時刻
    }
}
