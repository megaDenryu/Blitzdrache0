//! 外の様子を調べた後の結果: 外の様子の見張りが、全部の開いているファイルを調べて読み直した後に、エディターへ返す値。
//! エディターは、知らせをお知らせ欄へ出し、世界のファイルを読み直したなら編集中のチャンクを保って地面と表示を揃え直し、題名を揃える。

use blitz_design::{MValueObject, M不変Data};

use crate::お知らせ欄への命令def::お知らせ欄への命令;

/// 外の様子を調べた後の結果とは、お知らせ欄へ出す命令の列(起きた順)と、世界のファイルを読み直したかの組のことである。何も起きなかったときは、命令の列は空で、読み直していない。
#[must_use]
#[derive(Debug, Clone, Default, PartialEq)]
pub(in crate::エディターdef) struct 外の様子を調べた後の結果 {
    知らせlist: Vec<お知らせ欄への命令>,
    世界のファイルを読み直したか: bool,
}

impl M不変Data for 外の様子を調べた後の結果 {}
impl MValueObject for 外の様子を調べた後の結果 {}

impl 外の様子を調べた後の結果 {
    /// 知らせを後ろに足した結果。
    #[must_use]
    pub(super) fn with知らせを足した結果(mut self, 知らせlist: impl IntoIterator<Item = お知らせ欄への命令>) -> Self {
        self.知らせlist.extend(知らせlist);
        self
    }

    /// この結果の後ろに、後の結果の知らせを連ね、世界のファイルを読み直したかを合わせた結果。
    #[must_use]
    pub(super) fn 連結する(self, 後: Self) -> Self {
        Self {
            知らせlist: self.知らせlist.into_iter().chain(後.知らせlist).collect(),
            世界のファイルを読み直したか: self.世界のファイルを読み直したか || 後.世界のファイルを読み直したか,
        }
    }

    /// 世界のファイルを読み直したことにした結果。
    #[must_use]
    pub(super) fn with世界のファイルを読み直した(self) -> Self {
        Self { 世界のファイルを読み直したか: true, ..self }
    }

    /// 世界のファイルを読み直したか。
    pub(in crate::エディターdef) fn 世界のファイルを読み直したか(&self) -> bool {
        self.世界のファイルを読み直したか
    }

    /// 知らせを使い切って、お知らせ欄へ出す命令の列を返す。
    pub(in crate::エディターdef) fn into知らせlist(self) -> Vec<お知らせ欄への命令> {
        self.知らせlist
    }
}
