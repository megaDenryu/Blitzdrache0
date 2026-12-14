//! 外の様子を調べた後の結果: 外の様子の見張りが、全部の開いているファイルを調べて読み直した後に、エディターへ返す値。
//! エディターは、知らせをお知らせ欄へ出す。読み直した後の地面と表示は、世界のファイルも含めて、描く前の観測(開いているファイルの識別子と更新番号の比べ)が揃えるため、この値は読み直したファイルの種類を運ばない。

use blitz_design::{MValueObject, M不変Data};

use crate::お知らせ欄への命令def::お知らせ欄への命令;

/// 外の様子を調べた後の結果とは、お知らせ欄へ出す命令の列(起きた順)のことである。何も起きなかったときは、命令の列は空である。
#[must_use]
#[derive(Debug, Clone, Default, PartialEq)]
pub(in crate::エディターdef) struct 外の様子を調べた後の結果 {
    知らせlist: Vec<お知らせ欄への命令>,
}

impl M不変Data for 外の様子を調べた後の結果 {}
impl MValueObject for 外の様子を調べた後の結果 {}

impl 外の様子を調べた後の結果 {
    /// 知らせを末尾に足した結果を返す。
    pub(super) fn with知らせを足した(mut self, 知らせlist: impl IntoIterator<Item = お知らせ欄への命令>) -> Self {
        self.知らせlist.extend(知らせlist);
        self
    }

    /// 知らせを使い切って、お知らせ欄へ出す命令の列を返す。
    pub(in crate::エディターdef) fn into知らせlist(self) -> Vec<お知らせ欄への命令> {
        self.知らせlist
    }
}
