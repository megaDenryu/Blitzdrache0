//! 編集中のファイルの名前を付けて保存Result: 編集中のファイルの名前を付けて保存が、保存を頼めたか、画面でキャンセルして取りやめたかの区別。

use blitz_design::{MResult, MValueObject, M不変Data};

/// 編集中のファイルの名前を付けて保存Resultとは、編集中のファイルへ名前を付けて保存を頼めた(書き終えた結果は後から当てる)か、保存先を選ぶ画面でキャンセルして編集中のファイルも開いているファイルの管理も変えなかったかのことである。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum 編集中のファイルの名前を付けて保存Result {
    /// 新しい保存先への保存を頼んだ。保存先が替わるのは、書き終えた結果を当てたときである。
    頼んだ,
    /// 保存先を選ぶ画面でキャンセルした。
    取りやめた,
}

impl M不変Data for 編集中のファイルの名前を付けて保存Result {}
impl MValueObject for 編集中のファイルの名前を付けて保存Result {}
impl MResult for 編集中のファイルの名前を付けて保存Result {}
