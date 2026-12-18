//! @explain 選択の属性: メッシュが持つ選択を、選んだ領域と、その領域の要素ごとの真偽の列の組で表す値。

use blitz_design::{MValueObject, M不変Data};

use crate::{属性の値List, 属性の名前, 属性の鍵, 要素の領域};

/// @explain @contract @coupled 選択の属性とは、選んだ要素の領域と、その領域の要素の列と同じ長さの、要素ごとの真偽の値の列の組のことである。
/// メッシュの中では、名前が `選択` である属性として、領域ごとに値の列を持つ。選択の属性を持つ領域は高々1つである(選ぶ操作が保つ)。値の列の長さが領域の要素の数に等しいことは、要素の数を知るメッシュが確認する。
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct 選択の属性 {
    領域: 要素の領域,
    値list: 属性の値List,
}

impl M不変Data for 選択の属性 {}
impl MValueObject for 選択の属性 {}

impl 選択の属性 {
    // @explain 領域と値の列から作る。
    pub(crate) fn from領域と値list(領域: 要素の領域, 値list: 属性の値List) -> Self {
        Self { 領域, 値list }
    }

    // @explain 選んだ要素の領域。
    pub(crate) fn 領域(&self) -> 要素の領域 {
        self.領域
    }

    // @explain 値の列を取り出す。選択の属性を使い切って、メッシュへ置く値の列にするときに使う。
    pub(crate) fn into値list(self) -> 属性の値List {
        self.値list
    }

    // @explain メッシュの中で、この選択の属性を指す鍵。
    pub(crate) fn to鍵(&self) -> 属性の鍵 {
        属性の鍵::from名前と領域(属性の名前::選択, self.領域)
    }
}
