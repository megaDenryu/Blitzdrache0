//! 位相つきのメッシュの選択の読み取り: メッシュが持つ選択の属性を、選んだ要素と、選んだ頂点の識別子の並びへ直す計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): メッシュの値と不変条件は `位相つきのメッシュdef.rs` が持ち、このファイルは、入力(選択の属性)から答え(選んだ要素と、選んだ頂点の識別子の並び)を返す計算だけを持つ。

use std::collections::BTreeSet;

use blitz_design::MEntity;

use super::{位相つきのメッシュ, 辺の番号, 面の番号};
use crate::{属性の値の列, 属性の名前, 属性の鍵, 要素の領域, 選んだ要素, 頂点の識別子};

impl 位相つきのメッシュ {
    /// 選択の属性を、領域と識別子の集まりに直して読む。選択の属性を持つ領域は最大1つである(選ぶ操作が保つ)。選択の属性が無ければ無し。
    pub fn 選択を読む(&self) -> Option<選んだ要素> {
        self.選択の属性().map(|(領域, 値)| self.to選んだ要素(領域, 値.真偽list()))
    }

    /// 選択の属性を持つ領域と、その値の列。選択の属性を持つ領域は最大1つである(選ぶ操作が保つ)。選択が無ければ無し。
    pub(crate) fn 選択の属性(&self) -> Option<(要素の領域, &属性の値の列)> {
        [要素の領域::頂点, 要素の領域::辺, 要素の領域::面].into_iter().find_map(|領域| {
            let 鍵 = 属性の鍵::from名前と領域(属性の名前::選択, 領域);
            self.属性(&鍵).map(|値| (領域, 値))
        })
    }

    /// 選んだ面の番号の集合。選択が無いか、選択の領域が面でないか、真の面が1つも無ければ無し。
    pub(crate) fn find選んだ面の番号set(&self) -> Option<BTreeSet<面の番号>> {
        let 番号set = self.選択の属性().filter(|(領域, _)| *領域 == 要素の領域::面).map(|(_, 値)| 真の添字set(値.真偽list(), 面の番号::from添字))?;
        (!番号set.is_empty()).then_some(番号set)
    }

    /// 選んだ辺の番号の集合。選択が無いか、選択の領域が辺でないか、真の辺が1つも無ければ無し。
    pub(crate) fn find選んだ辺の番号set(&self) -> Option<BTreeSet<辺の番号>> {
        let 番号set = self.選択の属性().filter(|(領域, _)| *領域 == 要素の領域::辺).map(|(_, 値)| 真の添字set(値.真偽list(), 辺の番号::from添字))?;
        (!番号set.is_empty()).then_some(番号set)
    }

    /// 選んだ要素を、頂点の識別子の並びに直す。頂点はそのまま、辺は両端の頂点、面は角の頂点にする。同じ頂点は1回だけ並べ、識別子の順に並べる。選択が無ければ空である。
    pub fn calc選択の頂点の識別子list(&self) -> Vec<頂点の識別子> {
        let 頂点set: BTreeSet<頂点の識別子> = match self.選択を読む() {
            None => BTreeSet::new(),
            Some(選んだ要素::頂点(集合)) => 集合,
            Some(選んだ要素::辺(集合)) => 集合.iter().flat_map(|両端| [両端.小さい方の端().clone(), 両端.大きい方の端().clone()]).collect(),
            Some(選んだ要素::面(集合)) => self.面list().iter().filter(|面| 集合.contains(面.識別子())).flat_map(|面| self.面の角の頂点の識別子list(面)).collect(),
        };
        頂点set.into_iter().collect()
    }

    // 領域の真偽の列が真の要素を、識別子で集めた選んだ要素にする。前提: 真偽の列の長さが、領域の要素の数に等しい。
    fn to選んだ要素(&self, 領域: 要素の領域, 真偽list: &[bool]) -> 選んだ要素 {
        match 領域 {
            要素の領域::頂点 => 選んだ要素::頂点(self.頂点list().iter().zip(真偽list).filter(|(_, 選ぶか)| **選ぶか).map(|(頂点, _)| 頂点.識別子().clone()).collect()),
            要素の領域::辺 => 選んだ要素::辺(self.辺list().iter().zip(真偽list).filter(|(_, 選ぶか)| **選ぶか).map(|(辺, _)| self.辺の両端(辺)).collect()),
            要素の領域::面 => 選んだ要素::面(self.面list().iter().zip(真偽list).filter(|(_, 選ぶか)| **選ぶか).map(|(面, _)| 面.識別子().clone()).collect()),
        }
    }
}

// 真偽の列が真の添字を、番号にして集める。
fn 真の添字set<番号: Ord>(真偽list: &[bool], 番号にする: impl Fn(usize) -> 番号) -> BTreeSet<番号> {
    真偽list.iter().enumerate().filter(|(_, 真か)| **真か).map(|(添字, _)| 番号にする(添字)).collect()
}
