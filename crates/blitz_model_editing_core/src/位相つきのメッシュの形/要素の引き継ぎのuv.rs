//! @explain @purpose @see 要素の引き継ぎのuv: 出力の面の角1つの引き継ぎに従って、入力の面の角の UV から出力の値を作る計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 引き継ぎの値は `要素の引き継ぎdef.rs` が持ち、このファイルは、入力(入力の面の角の UV の列)から答え(出力の面の角の UV)を返す計算だけを持つ。真偽とスキンウェイトの値を流す計算と並ぶ、UV の値の流し方である。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断4。

use blitz_design::{MValueObject, M不変Data};

use super::{要素の引き継ぎ, 面の角の番号};
use crate::{UVの位置, 面の角のUV};

impl 要素の引き継ぎ<面の角の番号> {
    // @explain @contract 入力の面の角の UV の列から、出力の面の角の UV を作る。`写す` は写し、`混ぜる` は全部が `置いた` なら u と v をそれぞれ平均した位置にし、`割合で混ぜる` は全部が `置いた` なら u と v をそれぞれ割合で補間した位置にし、どちらも1つでも未設定があれば未設定にし、`受け継がない` は未設定にする。前提: 範囲内である。
    pub(super) fn calc面の角のuv(&self, 入力のuvlist: &[面の角のUV]) -> 面の角のUV {
        match self {
            Self::写す(番号) => 入力のuvlist[番号.添字()],
            Self::混ぜる(番号list) => calc重みを付けて混ぜた面の角のuv(入力のuvlist, 番号list.iter番号().map(|番号| (番号, 1.0))),
            Self::割合で混ぜる(番号list) => calc重みを付けて混ぜた面の角のuv(入力のuvlist, 番号list.iter番号と割合().map(|(番号, 割合)| (番号, 割合.値()))),
            Self::受け継がない => 面の角のUV::未設定,
        }
    }
}

// @explain 入力の面の角の UV を、重みを付けて混ぜた UV。全部が `置いた` なら、u と v をそれぞれ重みを付けて平均した位置にし、1つでも未設定があれば未設定にする。重みが全部 1 なら、平均である。
fn calc重みを付けて混ぜた面の角のuv(入力のuvlist: &[面の角のUV], mut 番号と重みlist: impl Iterator<Item = (面の角の番号, f64)>) -> 面の角のUV {
    let 和 = 番号と重みlist.try_fold(置いたUVの和::default(), |和, (番号, 重み)| match 入力のuvlist[番号.添字()] {
        面の角のUV::置いた(位置) => Some(和.with位置を重みを付けて足した(位置, 重み)),
        面の角のUV::未設定 => None,
    });
    和.map_or(面の角のUV::未設定, |和| 面の角のUV::置いた(和.to重みを付けた平均の位置()))
}

// @explain @contract 置いた UV の位置を、重みを付けて足し合わせた、u と v のそれぞれの重みを付けた和と、足した重みの和。有限の f32 を f64 で足すので、和は無限大にならない。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct 置いたUVの和 {
    uの和: f64,
    vの和: f64,
    重みの和: f64,
}

impl M不変Data for 置いたUVの和 {}
impl MValueObject for 置いたUVの和 {}

impl 置いたUVの和 {
    // @explain @contract UV の位置を、重みを付けて1つ足した和を返す。前提: 重みは 0 より大きい有限の実数である。
    #[must_use]
    fn with位置を重みを付けて足した(self, 位置: UVの位置, 重み: f64) -> Self {
        Self {
            uの和: self.uの和 + 重み * f64::from(位置.u()),
            vの和: self.vの和 + 重み * f64::from(位置.v()),
            重みの和: self.重みの和 + 重み,
        }
    }

    // @explain @contract 足した位置の、u と v をそれぞれ重みの和で割った位置。前提: 1つ以上足した(混ぜる引き継ぎは空でない)。重みが正なので、有限の値の重みを付けた平均は足した値の最小と最大の間にあり、f32 へ戻しても有限である。
    fn to重みを付けた平均の位置(&self) -> UVの位置 {
        assert!(self.重みの和 > 0.0, "混ぜる面の角は1つ以上ある不変条件が破れている");
        match UVの位置::try_from倍精度成分(self.uの和 / self.重みの和, self.vの和 / self.重みの和) {
            Ok(位置) => 位置,
            Err(理由) => panic!("有限の UV の平均は有限の単精度に収まる不変条件が破れている: {理由}"),
        }
    }
}
