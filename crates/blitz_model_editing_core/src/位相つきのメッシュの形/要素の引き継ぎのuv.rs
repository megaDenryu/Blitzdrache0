//! 要素の引き継ぎのuv: 出力の面の角1つの引き継ぎに従って、入力の面の角の UV から出力の値を作る計算。
//! 根拠(`.claude/規約/コード/分割.md` の切り出しの根拠義務の条5): 引き継ぎの値は `要素の引き継ぎdef.rs` が持ち、このファイルは、入力(入力の面の角の UV の列)から答え(出力の面の角の UV)を返す計算だけを持つ。真偽とスキンウェイトの値を流す計算と並ぶ、UV の値の流し方である。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断4。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::try_to単精度の無次元量;

use super::要素の引き継ぎ;
use crate::{UVの位置, 面の角のUV};

impl 要素の引き継ぎ<usize> {
    // 入力の面の角の UV の列から、出力の面の角の UV を作る。写すは写し、混ぜるは全部が置いたなら u と v をそれぞれ平均した位置にし、1つでも未設定があれば未設定にし、受け継がないは未設定にする。前提: 範囲内である。
    pub(super) fn calc面の角のuv(&self, 入力のuvlist: &[面の角のUV]) -> 面の角のUV {
        match self {
            Self::写す(添字) => 入力のuvlist[*添字],
            Self::混ぜる(添字list) => {
                let 和 = 添字list.iter番号().try_fold(置いたuvの和::default(), |和, 添字| match 入力のuvlist[添字] {
                    面の角のUV::置いた(位置) => Some(和.with足した(位置)),
                    面の角のUV::未設定 => None,
                });
                和.map_or(面の角のUV::未設定, |和| 面の角のUV::置いた(和.to平均の位置()))
            }
            Self::受け継がない => 面の角のUV::未設定,
        }
    }
}

// 置いた UV の位置を足し合わせた、u と v のそれぞれの和と、足した位置の数。有限の f32 を f64 で足すので、和は無限大にならない。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct 置いたuvの和 {
    uの和: f64,
    vの和: f64,
    個数: f64,
}

impl M不変Data for 置いたuvの和 {}
impl MValueObject for 置いたuvの和 {}

impl 置いたuvの和 {
    // UV の位置を1つ足した和を返す。
    #[must_use]
    fn with足した(self, 位置: UVの位置) -> Self {
        Self {
            uの和: self.uの和 + f64::from(位置.u()),
            vの和: self.vの和 + f64::from(位置.v()),
            個数: self.個数 + 1.0,
        }
    }

    // 足した位置の、u と v をそれぞれ平均した位置。前提: 1つ以上足した(混ぜる引き継ぎは空でない)。有限の値の平均は足した値の最小と最大の間にあるので、f32 へ戻しても有限である。
    fn to平均の位置(&self) -> UVの位置 {
        assert!(self.個数 >= 1.0, "混ぜる面の角は1つ以上ある不変条件が破れている");
        let 成分 = [self.uの和, self.vの和].map(|和| match try_to単精度の無次元量(和 / self.個数) {
            Ok(平均) => 平均,
            Err(理由) => panic!("有限の UV の平均は有限の単精度に収まる不変条件が破れている: {理由}"),
        });
        match UVの位置::try_from成分(成分[0], 成分[1]) {
            Ok(位置) => 位置,
            Err(理由) => panic!("有限の UV の平均は有限である不変条件が破れている: {理由}"),
        }
    }
}
