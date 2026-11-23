//! 選択の属性: メッシュが持つ選択を、選んだ領域と、その領域の要素ごとの真偽の列の組で表す値。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::{属性の値List, 属性の名前, 属性の鍵, 要素の領域, 辺の番号, 面の番号};

/// 選択の属性とは、選んだ要素の領域と、その領域の要素の列と同じ長さの、要素ごとの真偽の値の列の組のことである。
/// メッシュの中では、名前が `選択` である属性として、領域ごとに値の列を持つ。選択の属性を持つ領域は高々1つである(選ぶ操作が保つ)。値の列の長さが領域の要素の数に等しいことは、要素の数を知るメッシュが確かめる。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 選択の属性 {
    領域: 要素の領域,
    値list: 属性の値List,
}

impl M不変Data for 選択の属性 {}
impl MValueObject for 選択の属性 {}

impl 選択の属性 {
    // 領域と値の列から作る。
    pub(crate) fn from領域と値list(領域: 要素の領域, 値list: 属性の値List) -> Self {
        Self { 領域, 値list }
    }

    // 選んだ要素の領域。
    pub(crate) fn 領域(&self) -> 要素の領域 {
        self.領域
    }

    // 要素ごとの値の列。
    pub(crate) fn 値list(&self) -> &属性の値List {
        &self.値list
    }

    // 値の列を取り出す。選択の属性を使い切って、メッシュへ置く値の列にするときに使う。
    pub(crate) fn into値list(self) -> 属性の値List {
        self.値list
    }

    // メッシュの中で、この選択の属性を指す鍵。
    pub(crate) fn to鍵(&self) -> 属性の鍵 {
        属性の鍵::from名前と領域(属性の名前::選択, self.領域)
    }

    // 領域が面のとき、選んだ面(値が true の面)の番号の集合を返す。領域が面でないか、選んだ面が1つも無ければ None を返す。
    pub(crate) fn find面の番号set(&self) -> Option<BTreeSet<面の番号>> {
        self.find選んだ番号set(要素の領域::面, 面の番号::from添字)
    }

    // 領域が辺のとき、選んだ辺(値が true の辺)の番号の集合を返す。領域が辺でないか、選んだ辺が1つも無ければ None を返す。
    pub(crate) fn find辺の番号set(&self) -> Option<BTreeSet<辺の番号>> {
        self.find選んだ番号set(要素の領域::辺, 辺の番号::from添字)
    }

    // 指定した領域のとき、値が true の要素の番号の集合を返す。領域が違うか、値の種類が真偽でないか、値が true の要素が1つも無ければ None を返す。
    fn find選んだ番号set<番号: Ord>(&self, 領域: 要素の領域, 番号にする: impl Fn(usize) -> 番号) -> Option<BTreeSet<番号>> {
        if self.領域 != 領域 {
            return None;
        }
        let 番号set: BTreeSet<番号> = self.値list.真偽list()?.iter().enumerate().filter(|(_, 選ばれているか)| **選ばれているか).map(|(添字, _)| 番号にする(添字)).collect();
        (!番号set.is_empty()).then_some(番号set)
    }
}
