//! @explain @purpose 拾った要素: シーンビューでカーソルが指したモデルの要素1つ(頂点・辺・面のどれか)。モデルの道具が、選択を置き換えるか足し引きするコマンドを作る材料にする。
//! 要素は識別子で持ち、メッシュの中の番号で持たない。番号は計算し直すたびに変わり、識別子は下の層が変わっても同じ要素を指すためである。
//! 今の選択へ押した要素を足し引きする計算・押した要素だけの選択・指定した領域の空の選択は、選んだ要素の集合の演算であり、型 `拾った要素` に持たせる。クリックの意味(置き換えるか足し引きするか)を決めるのは道具である。
//! 本体で拾った鏡像の像の側の要素から、扱う形の元の側の要素へたどる計算は `像の側から元の側へたどる計算` が持つ。

use std::collections::BTreeSet;

use blitz_design::{MValueObject, M不変Data};
use blitz_model_editing_core::{要素の領域, 辺の両端, 選んだ要素, 面の識別子, 頂点の識別子};

#[path = "拾った要素def/像の側から元の側へたどる計算.rs"]
mod 像の側から元の側へたどる計算;
#[path = "拾った要素def/扱う形と本体の頂点の位置の表def.rs"]
mod 扱う形と本体の頂点の位置の表def;

/// @explain 拾った要素とは、シーンビューでカーソルが指した、モデルの頂点の識別子か、辺の両端の頂点の識別子の組か、面の識別子のことである。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 拾った要素 {
    頂点(頂点の識別子),
    辺(辺の両端),
    面(面の識別子),
}

impl M不変Data for 拾った要素 {}
impl MValueObject for 拾った要素 {}

impl 拾った要素 {
    /// @explain 領域の要素を1つも選んでいない空の選択。選択を外すときに使う。
    pub fn empty選択(領域: 要素の領域) -> 選んだ要素 {
        match 領域 {
            要素の領域::頂点 => 選んだ要素::頂点(BTreeSet::new()),
            要素の領域::辺 => 選んだ要素::辺(BTreeSet::new()),
            要素の領域::面 => 選んだ要素::面(BTreeSet::new()),
        }
    }

    pub fn to要素だけの選択(&self) -> 選んだ要素 {
        self.calc足し引きした選択(None)
    }

    /// @explain 今の選択へこの要素を足すか、すでに選んでいれば外した選択。今の選択が None か、この要素と別の領域なら、この要素だけの選択を返す。
    pub fn calc足し引きした選択(&self, 今の選択: Option<&選んだ要素>) -> 選んだ要素 {
        match self {
            Self::頂点(識別子) => 選んだ要素::頂点(calc足し引きしたset(find今の頂点set(今の選択), 識別子)),
            Self::辺(両端) => 選んだ要素::辺(calc足し引きしたset(find今の辺set(今の選択), 両端)),
            Self::面(識別子) => 選んだ要素::面(calc足し引きしたset(find今の面set(今の選択), 識別子)),
        }
    }
}

// @explain 今の選択が頂点なら、その集合。
fn find今の頂点set(今の選択: Option<&選んだ要素>) -> Option<&BTreeSet<頂点の識別子>> {
    match 今の選択 {
        Some(選んだ要素::頂点(set)) => Some(set),
        Some(選んだ要素::辺(_) | 選んだ要素::面(_)) | None => None,
    }
}

// @explain 今の選択が辺なら、その集合。
fn find今の辺set(今の選択: Option<&選んだ要素>) -> Option<&BTreeSet<辺の両端>> {
    match 今の選択 {
        Some(選んだ要素::辺(set)) => Some(set),
        Some(選んだ要素::頂点(_) | 選んだ要素::面(_)) | None => None,
    }
}

// @explain 今の選択が面なら、その集合。
fn find今の面set(今の選択: Option<&選んだ要素>) -> Option<&BTreeSet<面の識別子>> {
    match 今の選択 {
        Some(選んだ要素::面(set)) => Some(set),
        Some(選んだ要素::頂点(_) | 選んだ要素::辺(_)) | None => None,
    }
}

// @explain 今の集合へ押した要素を足し、すでに入っていれば外した集合。今の集合が無ければ、押した要素だけの集合である。
fn calc足し引きしたset<要素: Ord + Clone>(今のset: Option<&BTreeSet<要素>>, 押した要素: &要素) -> BTreeSet<要素> {
    let mut 新しいset = 今のset.cloned().unwrap_or_default();
    if !新しいset.remove(押した要素) {
        新しいset.insert(押した要素.clone());
    }
    新しいset
}
