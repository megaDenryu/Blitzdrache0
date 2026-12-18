//! @explain @purpose 編集中のファイルを閉じたかResult: 指定した編集中のファイルを、保存していなければ問うてから閉じた結果の区別。閉じたか(キャンセルか保存の失敗で閉じなかったか)を型で返し、呼ぶ側が閉じた後に開いているかを調べ直さずに済むようにする。

use blitz_design::{MResult, M不変Data};

use crate::お知らせ欄への命令def::お知らせ欄への命令;

/// @proof 編集中のファイルを閉じたかResultとは、編集中のファイルを閉じたか、閉じなかったか(未保存の確認でキャンセルしたか、保存できなかったか)と、どちらの場合もお知らせ欄への命令のListの組のことである。
#[must_use]
#[derive(Clone)]
pub(crate) enum 編集中のファイルを閉じたかResult {
    /// @explain 閉じた。知らせは自動保存の失敗である。
    閉じた { 知らせlist: Vec<お知らせ欄への命令> },
    /// @explain 閉じなかった。知らせは保存できなかった理由か、空である。
    閉じなかった { 知らせlist: Vec<お知らせ欄への命令> },
}

impl M不変Data for 編集中のファイルを閉じたかResult {}
impl MResult for 編集中のファイルを閉じたかResult {}
