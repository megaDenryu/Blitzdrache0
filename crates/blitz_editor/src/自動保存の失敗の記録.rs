//! @explain 復旧や終了のときなど、お知らせ欄に出さない自動保存の失敗も記録に残す。

use blitz_editor_core::自動保存Error;

use crate::保存のお知らせの文::自動保存の失敗のお知らせの文;

pub(crate) fn 自動保存の失敗をログへ書く(失敗: &自動保存Error) {
    log::warn!("[blitz_editor] {}", 自動保存の失敗のお知らせの文(失敗).ログの1行());
}
