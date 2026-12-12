//! 答え待ちの問いを扱った結果: 答え待ちの問いの持ち主が、問いを画面へ出すか画面が受けた答えを行ったときに、エディターへ返す値。
//! エディターは、後始末Listを行い、知らせをお知らせ欄へ出し、求める再描画を描画の予定へ渡す。持ち主は後始末もお知らせ欄も再描画の予定も持たないため、結果の値で返す。

use blitz_display::アプリのウインドウdef::再描画の要求;

use super::super::部品が求める後始末list::部品が求める後始末List;
use crate::お知らせ欄への命令def::お知らせ欄への命令;

/// 答え待ちの問いを扱った結果とは、エディターが続けて行う後始末Listと、お知らせ欄へ出す命令の列(起きた順)と、求める再描画の要求の組のことである。何も起きなかったときは、後始末Listと命令の列は空で、再描画を求めない。
#[must_use]
#[derive(Debug)]
pub(in crate::エディターdef) struct 答え待ちの問いを扱った結果 {
    後始末list: 部品が求める後始末List,
    知らせlist: Vec<お知らせ欄への命令>,
    求める再描画: 再描画の要求,
}

impl 答え待ちの問いを扱った結果 {
    /// 何も起きなかった結果。
    pub(in crate::エディターdef) fn 何も起きなかった() -> Self {
        Self {
            後始末list: 部品が求める後始末List::default(),
            知らせlist: Vec::new(),
            求める再描画: 再描画の要求::要求なし,
        }
    }

    /// 後始末Listを置き換えた結果。
    pub(in crate::エディターdef) fn with後始末list(self, 後始末list: 部品が求める後始末List) -> Self {
        Self { 後始末list, ..self }
    }

    /// 知らせを後ろに足した結果。
    pub(in crate::エディターdef) fn with知らせを足した(mut self, 知らせlist: impl IntoIterator<Item = お知らせ欄への命令>) -> Self {
        self.知らせlist.extend(知らせlist);
        self
    }

    /// 求める再描画を、今の要求と与えた要求のうち早い方にした結果。
    pub(in crate::エディターdef) fn with求める再描画(self, 再描画: 再描画の要求) -> Self {
        Self {
            求める再描画: self.求める再描画.早い方を選ぶ(再描画),
            ..self
        }
    }

    /// この結果の後ろに、後の結果を連ねた結果。
    pub(in crate::エディターdef) fn 連結する(self, 後: Self) -> Self {
        Self {
            後始末list: self.後始末list.into_iter().chain(後.後始末list).collect(),
            知らせlist: self.知らせlist.into_iter().chain(後.知らせlist).collect(),
            求める再描画: self.求める再描画.早い方を選ぶ(後.求める再描画),
        }
    }

    /// 使い切って、後始末Listと知らせの列と求める再描画に分ける。
    pub(in crate::エディターdef) fn into後始末listと知らせlistと求める再描画(self) -> (部品が求める後始末List, Vec<お知らせ欄への命令>, 再描画の要求) {
        (self.後始末list, self.知らせlist, self.求める再描画)
    }
}
