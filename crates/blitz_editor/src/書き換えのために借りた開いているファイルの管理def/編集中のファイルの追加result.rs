//! 編集中のファイルの追加Result: 編集中のファイルを新しく作る操作または開く操作で、編集中のファイルを足せたか、画面でキャンセルして取りやめたかの区別。

use blitz_design::{MResult, MValueObject, M不変Data};
use blitz_editor_core::開いている編集ファイルの識別子;

/// 編集中のファイルの追加Resultとは、開いているファイルの管理へ編集中のファイルを足せた(足した編集中のファイルの識別子を持つ)か、保存先を選ぶ画面でキャンセルして編集中のファイルも開いているファイルの管理も変えなかったかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 編集中のファイルの追加Result {
    /// 編集中のファイルを足した。
    追加した {
        /// 足した編集中のファイルの識別子。
        識別子: 開いている編集ファイルの識別子,
    },
    /// 保存先を選ぶ画面でキャンセルした。
    取りやめた,
}

impl M不変Data for 編集中のファイルの追加Result {}
impl MValueObject for 編集中のファイルの追加Result {}
impl MResult for 編集中のファイルの追加Result {}
