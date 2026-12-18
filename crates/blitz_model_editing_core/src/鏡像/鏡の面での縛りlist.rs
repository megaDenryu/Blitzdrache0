//! @explain @purpose 鏡の面での縛りList: 動かす頂点の列の全部の頂点について、効く鏡像の層ごとの縛りを、頂点の順に並べて持つ値。
//! 頂点を動かすコマンドの確認と、シェイプキーの頂点のドラッグの事前計算が、同じ値で変位を縛る。事前計算はつかんだときに1回作って持ち、毎フレーム同じ縛りで変位を縛る。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{ローカル, 変位};

use super::鏡の面での縛りdef::鏡の面での縛り;
use super::鏡の面での縛り方def::鏡の面での縛り方;

/// @proof @contract 鏡の面での縛りListとは、動かす頂点の列の各頂点について、その頂点を動かす層より上にある効く鏡像の層ごとの縛りを、動かす頂点の添字の順に並べた列のことである。同じ頂点の縛りは、効く鏡像の層の下から順に並ぶ。
/// 効く鏡像の層の入力に識別子で見つからない頂点は、その層の縛りを持たない。どの縛りも持たない頂点の変位は縛らない。
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct 鏡の面での縛りList {
    縛りlist: Vec<鏡の面での縛り>,
}

impl M不変Data for 鏡の面での縛りList {}
impl MValueObject for 鏡の面での縛りList {}

impl 鏡の面での縛りList {
    // @explain 効く鏡像の層の下から順に並べた縛りの列から作る。動かす頂点の添字の順へ安定に並べ替えるので、同じ頂点の縛りは効く鏡像の層の下から順のまま残る。
    pub(crate) fn from下の鏡像の層から順の縛りlist(mut 縛りlist: Vec<鏡の面での縛り>) -> Self {
        縛りlist.sort_by_key(鏡の面での縛り::動かす頂点の添字);
        Self { 縛りlist }
    }

    // @explain 動かす頂点の列と同じ順の変位の列を、頂点ごとに、効く鏡像の層の下から順に縛った変位の列。縛りを持たない頂点の変位はそのまま返す。縛りが無ければ、変位の列を読むだけで、列を新しく作らない。
    pub(crate) fn iter縛った変位<'a>(&'a self, 変位list: impl Iterator<Item = 変位<ローカル>> + 'a, 縛り方: 鏡の面での縛り方) -> impl Iterator<Item = 変位<ローカル>> + 'a {
        let mut 残る縛りlist = self.縛りlist.iter().peekable();
        変位list.enumerate().map(move |(動かす頂点の添字, 変位)| {
            let mut 縛った変位 = 変位;
            while let Some(縛り) = 残る縛りlist.next_if(|縛り| 縛り.動かす頂点の添字() == 動かす頂点の添字) {
                縛った変位 = 縛り.calc縛った変位(縛った変位, 縛り方);
            }
            縛った変位
        })
    }
}
