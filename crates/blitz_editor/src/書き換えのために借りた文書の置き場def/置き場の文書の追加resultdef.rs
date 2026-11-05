//! 置き場の文書の追加Result: 置き場の文書を新しく作る・開くが、文書を足せたか、画面でキャンセルして取りやめたかの区別。

use blitz_design::{MResult, MValueObject, M不変Data};
use blitz_editor_core::開いている編集ファイルの識別子;

/// 置き場の文書の追加Resultとは、置き場へ文書を足せた(足した文書の識別子を持つ)か、保存先を選ぶ画面でキャンセルして文書も置き場も変えなかったかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 置き場の文書の追加Result {
    /// 文書を足した。
    追加した {
        /// 足した文書の識別子。
        識別子: 開いている編集ファイルの識別子,
    },
    /// 保存先を選ぶ画面でキャンセルした。
    取りやめた,
}

impl M不変Data for 置き場の文書の追加Result {}
impl MValueObject for 置き場の文書の追加Result {}
impl MResult for 置き場の文書の追加Result {}
