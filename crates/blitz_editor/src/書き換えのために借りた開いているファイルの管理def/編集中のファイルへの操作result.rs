//! @explain 編集中のファイルへの操作Result: 識別子で名指した編集中のファイルへ、保存する・履歴の操作を行う・閉じるのどれかを行ったか、行わなかったかの区別。行ったときは、自動保存を同期したときの失敗を持つ。

use blitz_design::{MResult, MValueObject, M不変Data};
use blitz_editor_core::自動保存ErrorList;

/// @proof 編集中のファイルへの操作Resultとは、編集中のファイルへ保存・履歴の操作・閉じるを行った(自動保存を同期したときの失敗を持つ)か、編集中のファイルが無いか履歴を戻せる項目が無く何も変えなかったかのことである。
#[must_use]
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum 編集中のファイルへの操作Result {
    操作した {
        /// @explain 自動保存を同期したか捨てたときの失敗。無ければ空。
        自動保存の失敗: 自動保存ErrorList,
    },
    /// @explain 編集中のファイルが無いか、履歴を戻せる項目が無く、何も変えなかった。
    何もしなかった,
}

impl M不変Data for 編集中のファイルへの操作Result {}
impl MValueObject for 編集中のファイルへの操作Result {}
impl MResult for 編集中のファイルへの操作Result {}
