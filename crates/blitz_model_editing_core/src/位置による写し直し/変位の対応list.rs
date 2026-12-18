//! @explain 今の頂点ごとの変位の対応と、控えの頂点ごとの対応の有無。
use super::変位の対応def::{変位の対応, 控えの頂点の添字};
use super::{値を写し直す控え, 控えた値の頂点, 範囲の外の扱い};
use crate::位相つきのメッシュ;
use crate::属性の層の形::控えた形;
use blitz_design::{MEntity, MValueObject, M不変Data};
use blitz_math::{ローカル, 変位};

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 変位の対応List {
    対応list: Vec<変位の対応>,
    対応済みかlist: Vec<bool>,
}

impl M不変Data for 変位の対応List {}
impl MValueObject for 変位の対応List {}

impl 変位の対応List {
    pub(crate) fn from形と入力(形: &控えた形, 入力: &位相つきのメッシュ) -> Self {
        let 添字list: Vec<_> = (0..形.頂点list().len()).map(控えの頂点の添字::from添字).collect();
        let 頂点list = 形.頂点list().iter().zip(&添字list).map(|(頂点, 添字)| 控えた値の頂点::from識別子と位置と値(頂点.識別子(), 頂点.位置(), 添字)).collect();
        let 対応list = 値を写し直す控え::from頂点と面(頂点list, 形.面list()).calc今のメッシュへ写し直した値list(入力, &範囲の外の扱い::控えの範囲から遠ければ既定の値 { 既定の値: 変位の対応::範囲外 });
        let mut 対応済みかlist = vec![false; 添字list.len()];
        for 添字 in 対応list.iter().flat_map(変位の対応::iter使った控えの頂点の添字) {
            対応済みかlist[添字] = true;
        }
        Self { 対応list, 対応済みかlist }
    }

    pub(crate) fn iter対応済みか(&self) -> impl Iterator<Item = bool> + '_ {
        self.対応済みかlist.iter().copied()
    }

    pub(crate) fn iter写し直した変位<'a>(&'a self, 元の変位list: &'a [変位<ローカル>]) -> impl Iterator<Item = 変位<ローカル>> + 'a {
        self.対応list.iter().map(move |対応| 対応.calc変位(元の変位list))
    }
}
