//! @purpose @explain 局所光源列の検査が使う点光源の組み立て。担うのは、位置と影響半径と可視性だけを変えた1件を作ることである。
//! 検査そのものは持たない。

use blitz_math::{メートル, 大域メートル, 大域ワールド位置};

use crate::クラスタ多光源::影響半径;
use crate::点光源入力;
use crate::{光強度, 光色, 点光源の可視性};

impl 点光源入力 {
    pub(super) fn from横の位置で影なし(x: f64) -> Self {
        Self::from横の位置と半径と可視性(x, 既定の半径(), 点光源の可視性::影なし)
    }

    pub(super) fn from横の位置で影を落とす(x: f64) -> Self {
        Self::from横の位置と半径と可視性(x, 既定の半径(), 点光源の可視性::立方体影)
    }

    pub(super) fn from横の位置と半径と可視性(x: f64, 半径: 影響半径, 可視性: 点光源の可視性) -> Self {
        let 白 = 光色::try_new(1.0, 1.0, 1.0).unwrap_or_else(|エラー| panic!("検査の点光源を作れない: {エラー}"));
        let 強度 = 光強度::try_new(1.0).unwrap_or_else(|エラー| panic!("検査の点光源を作れない: {エラー}"));
        let 位置 = 大域ワールド位置::new(大域メートル::new(x), 大域メートル::new(0.0), 大域メートル::new(0.0));
        Self::try_new(位置, 白, 強度, 半径, 可視性).unwrap_or_else(|エラー| panic!("検査の点光源を作れない: {エラー}"))
    }
}

pub(super) fn 既定の半径() -> 影響半径 {
    影響半径::try_new(メートル::new(10.0)).unwrap_or_else(|エラー| panic!("検査の点光源を作れない: {エラー}"))
}
