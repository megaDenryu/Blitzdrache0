//! @explain @purpose 移った先を追った結果: 移った先を追う流れが、外で消えた開いているファイルの移った先を探して保存先を替えた後に、呼び手へ返す値。
//! 呼び手は、知らせをお知らせ欄へ出し、保存先を替えて調べ直した外の様子で、調べた外の様子を差し替える。書いている途中の保存があるために今は替えられなかったファイルは、書き終えてから探し直せるように、識別子を運ぶ。

use blitz_design::{MValueObject, M不変Data};
use blitz_editor_core::開いている編集ファイルの識別子;

use crate::お知らせ欄への命令def::お知らせ欄への命令;
use crate::書き換えのために借りた開いているファイルの管理def::開いているファイルの外の様子;

/// @proof @contract 移った先を追った結果とは、お知らせ欄へ出す命令の列(起きた順)と、保存先を替えて外の様子を調べ直したファイルの外の様子と、書いている途中の保存があるために今は替えられなかったファイルの識別子の列の組のことである。何も起きなかったときは、3つとも空である。
#[must_use]
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct 移った先を追った結果 {
    知らせlist: Vec<お知らせ欄への命令>,
    調べ直した外の様子list: Vec<開いているファイルの外の様子>,
    今は替えられなかったファイルlist: Vec<開いている編集ファイルの識別子>,
}

impl M不変Data for 移った先を追った結果 {}
impl MValueObject for 移った先を追った結果 {}

impl 移った先を追った結果 {
    pub(super) fn with知らせを足した(mut self, 知らせlist: impl IntoIterator<Item = お知らせ欄への命令>) -> Self {
        self.知らせlist.extend(知らせlist);
        self
    }

    pub(super) fn with調べ直した外の様子を足した(mut self, 外の様子: impl IntoIterator<Item = 開いているファイルの外の様子>) -> Self {
        self.調べ直した外の様子list.extend(外の様子);
        self
    }

    pub(super) fn with今は替えられなかったファイルを足した(mut self, 識別子: 開いている編集ファイルの識別子) -> Self {
        self.今は替えられなかったファイルlist.push(識別子);
        self
    }

    /// @explain その識別子のファイルの、保存先を替えた後に調べ直した外の様子。そのファイルの保存先を替えなかったときは無い。
    pub(crate) fn find調べ直した外の様子(&self, 識別子: 開いている編集ファイルの識別子) -> Option<開いているファイルの外の様子> {
        self.調べ直した外の様子list.iter().find(|外の様子| 外の様子.識別子() == 識別子).cloned()
    }

    /// @explain 書いている途中の保存があるために、今は保存先を替えられなかったファイルの識別子。
    pub(crate) fn 今は替えられなかったファイルlist(&self) -> &[開いている編集ファイルの識別子] {
        &self.今は替えられなかったファイルlist
    }

    pub(crate) fn into知らせlist(self) -> Vec<お知らせ欄への命令> {
        self.知らせlist
    }
}
