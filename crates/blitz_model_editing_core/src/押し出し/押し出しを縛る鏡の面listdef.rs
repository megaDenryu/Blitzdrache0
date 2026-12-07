//! 押し出しを縛る鏡の面List: 押し出しが持つ、鏡の面の列。ふたの頂点の変位を下の鏡の面から順に縛り、鏡の面の上の継ぎ目の辺を見分ける。
//! 参照: `_doc/設計/鏡像の縛りの残りと健康診断の読みやすさ/任務M2の設計.md` の 11.1。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 位置, 変位};

use super::押し出しを縛る鏡の面def::押し出しを縛る鏡の面;
use crate::層の識別子;

// 押し出しを縛る鏡の面Listとは、押し出しを縛る鏡の面を、積み重ねの下から順に並べた列のことである。空なら、押し出しは縛らずに今までどおり働く。
// 近似: 縛りに使う位置は押し出しの入力の位置であり、鏡像の層の入力の位置ではない。押し出す層と鏡像の層のあいだに位置を変える層があると、その分だけずれる。
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct 押し出しを縛る鏡の面List {
    鏡の面list: Vec<押し出しを縛る鏡の面>, // 積み重ねの下から順
}

impl M不変Data for 押し出しを縛る鏡の面List {}
impl MValueObject for 押し出しを縛る鏡の面List {}

impl 押し出しを縛る鏡の面List {
    // 積み重ねの下から順に並べた鏡の面の列から作る。
    pub(crate) fn from下から順の鏡の面list(鏡の面list: Vec<押し出しを縛る鏡の面>) -> Self {
        Self { 鏡の面list }
    }

    // 積み重ねの下から順の鏡の面の列。
    pub(crate) fn 鏡の面list(&self) -> &[押し出しを縛る鏡の面] {
        &self.鏡の面list
    }

    // 並べ替えで手動編集の層の上へ来た鏡の面(下から順)を、今の列の下へ足した列。足す鏡の面は、今の列のどの鏡の面よりも下にある(手動編集の層を下へ動かすとき)。
    #[must_use]
    pub(crate) fn with下へ足した(&self, 足す鏡の面list: impl IntoIterator<Item = 押し出しを縛る鏡の面>) -> Self {
        Self::from下から順の鏡の面list(足す鏡の面list.into_iter().chain(self.鏡の面list.iter().copied()).collect())
    }

    // 並べ替えで手動編集の層より下へ行った鏡像の層からコピーした鏡の面を外した列。外す鏡の面は鏡像の層の識別子で見分ける。
    #[must_use]
    pub(crate) fn with鏡像の層を外した(&self, 外す鏡像の層list: &[層の識別子]) -> Self {
        Self::from下から順の鏡の面list(self.鏡の面list.iter().filter(|鏡の面| !外す鏡像の層list.contains(&鏡の面.鏡像の層())).copied().collect())
    }

    // 押し出しの入力の上の位置にある頂点へ足す変位を、下の鏡の面から順に縛った変位。列が空なら変位をそのまま返す。
    pub(super) fn calc縛った変位(&self, 頂点の位置: 位置<ローカル>, 変位: 変位<ローカル>) -> 変位<ローカル> {
        self.鏡の面list.iter().fold(変位, |縛った変位, 鏡の面| 鏡の面.calc縛った変位(頂点の位置, 縛った変位))
    }

    // 辺の両端が、継ぎ目をつなぐ同じ鏡の面の上にあるか。真なら、押し出しはその辺から側面を作らない。
    pub(super) fn 継ぎ目の辺か(&self, 始点の位置: 位置<ローカル>, 終点の位置: 位置<ローカル>) -> bool {
        self.鏡の面list.iter().any(|鏡の面| 鏡の面.継ぎ目の辺か(始点の位置, 終点の位置))
    }
}
