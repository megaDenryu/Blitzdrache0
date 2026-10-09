//! 粗マスの計算が途中で使う、倍精度の高さと正規化する前の層の重みの組。粗マスの升内平均・制御点の値・格子点へ補間した値がこの形を持つ。
//! ブラウザ版はこれらを倍精度で持ち、単精度の高さと合計255の重みへ写すのは格子点へ書くときだけである。

use blitz_design::{MValueObject, M不変Data};
use blitz_math::{メートル, 倍精度の無次元量を単精度へ狭める};

use crate::地表材質::正規化する前の層の重み;

// 倍精度の高さと層の重みとは、倍精度の高さと正規化する前の4層の重みの組のことである。
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct 倍精度の高さと層の重み {
    高さ: f64,
    重み: 正規化する前の層の重み,
}

impl M不変Data for 倍精度の高さと層の重み {}
impl MValueObject for 倍精度の高さと層の重み {}

impl 倍精度の高さと層の重み {
    pub(crate) fn 生成する(高さ: f64, 重み: 正規化する前の層の重み) -> Self {
        Self { 高さ, 重み }
    }

    pub(crate) fn 高さ(&self) -> f64 {
        self.高さ
    }

    // 格子点へ書く単精度の高さ。有限の高さの平均と補間は単精度に収まる。
    pub(crate) fn 単精度の高さ(&self) -> メートル {
        match 倍精度の無次元量を単精度へ狭める(self.高さ) {
            Ok(狭めた) => メートル::生成する(狭めた),
            Err(失敗) => panic!("有限の高さの平均と補間は単精度に収まるという不変条件が破られた: {失敗}"),
        }
    }

    pub(crate) fn 重み(&self) -> 正規化する前の層の重み {
        self.重み
    }

    pub(crate) fn 高さを置き換えた値(self, 高さ: f64) -> Self {
        Self { 高さ, ..self }
    }

    pub(crate) fn 重みを置き換えた値(self, 重み: 正規化する前の層の重み) -> Self {
        Self { 重み, ..self }
    }
}
