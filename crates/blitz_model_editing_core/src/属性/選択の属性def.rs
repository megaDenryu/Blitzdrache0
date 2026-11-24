//! 選択の属性: メッシュが持つ選択を、選んだ領域と、その領域の要素ごとの真偽の列の組で表す値。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};

use crate::{属性の値List, 属性の名前, 属性の鍵, 要素の領域, 辺の番号, 選択の参照, 面の番号};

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
        self.to参照()?.find面の番号set().filter(|番号set| !番号set.is_empty())
    }

    // 領域が辺のとき、選んだ辺(値が true の辺)の番号の集合を返す。領域が辺でないか、選んだ辺が1つも無ければ None を返す。
    pub(crate) fn find辺の番号set(&self) -> Option<BTreeSet<辺の番号>> {
        self.to参照()?.find辺の番号set().filter(|番号set| !番号set.is_empty())
    }

    // 値を複製せずに借りた選択の参照。値の種類が真偽でなければ None を返す。
    fn to参照(&self) -> Option<選択の参照<'_>> {
        self.値list.真偽list().map(|真偽list| 選択の参照::from領域と真偽list(self.領域, 真偽list))
    }
}
