//! 開いているファイル1つか複数の自動保存の操作で起きた失敗をまとめたList。層3はこの失敗をログへ書かないため、書き手のスレッドが後で返す失敗も、今の操作の失敗も、この値に並べて層6へ返し、層6が全部をお知らせ欄とログへ出す。
//! 参照: `_doc/設計/モデル編集の道具のテクスチャと材質/境目の契約の設計.md`「判断5」。

use blitz_design::{MValueObject, M不変Data};

use crate::自動保存Error;

/// 自動保存ErrorListとは、自動保存のファイルを書けなかったか消せなかった失敗を、起きた順に並べたListのことである。失敗が無ければ空である。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct 自動保存ErrorList(Vec<自動保存Error>);

impl M不変Data for 自動保存ErrorList {}
impl MValueObject for 自動保存ErrorList {}

impl 自動保存ErrorList {
    /// 失敗が1つも無いか。
    pub fn 空か(&self) -> bool {
        self.0.is_empty()
    }

    /// 失敗を起きた順に読む。
    pub fn iter失敗(&self) -> impl Iterator<Item = &自動保存Error> {
        self.0.iter()
    }

    // 末尾に1つの失敗を足したListを返す。
    pub(crate) fn with失敗を足した(mut self, 失敗: 自動保存Error) -> Self {
        self.0.push(失敗);
        self
    }

    // 末尾に失敗の列を順に足したListを返す。列が空なら今のまま返す。
    pub(crate) fn with失敗の列を足した(mut self, 失敗の列: impl IntoIterator<Item = 自動保存Error>) -> Self {
        self.0.extend(失敗の列);
        self
    }
}

impl FromIterator<自動保存Error> for 自動保存ErrorList {
    fn from_iter<要素List: IntoIterator<Item = 自動保存Error>>(要素list: 要素List) -> Self {
        Self(要素list.into_iter().collect())
    }
}

impl IntoIterator for 自動保存ErrorList {
    type Item = 自動保存Error;
    type IntoIter = std::vec::IntoIter<自動保存Error>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}
