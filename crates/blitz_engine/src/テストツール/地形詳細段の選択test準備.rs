//! @explain 選択の検査が共通して使う設定と視点。基準距離200メートル・ヒステリシス幅10メートル・最も粗い詳細段4という本番と同じ値を持つ。

#![allow(clippy::unwrap_used)]

use blitz_math::{大域メートル, 大域ワールド位置};
use blitz_render::地形詳細段;

use crate::{チャンク座標, 地形LOD選択器, 地形LOD選択設定};

pub(crate) const 基準距離: f64 = 200.0;
pub(crate) const ヒステリシス幅: f64 = 10.0;
pub(crate) const 一辺: f64 = 100.0;

fn calc設定() -> 地形LOD選択設定 {
    地形LOD選択設定::try_new(大域メートル::new(基準距離), 大域メートル::new(ヒステリシス幅), 地形詳細段::from番号(4)).unwrap()
}

pub(crate) fn calc選択器() -> 地形LOD選択器 {
    地形LOD選択器::try_new(calc設定(), 大域メートル::new(一辺)).unwrap()
}

/// @explain X方向へ`x`メートルの位置。Zは0であり、原点チャンクは[0,100]×[0,100]を占める。
pub(crate) fn 視点(x: f64) -> 大域ワールド位置 {
    大域ワールド位置::new(大域メートル::new(x), 大域メートル::new(0.0), 大域メートル::new(0.0))
}

/// @explain 1チャンクだけを常駐させて詳細段を参照する。隣接が1つも常駐しないため緩和は働かない。
pub(crate) fn 単独の詳細段(選択器: &mut 地形LOD選択器, x: f64) -> 地形詳細段 {
    let mut 受け皿 = Vec::new();
    選択器.詳細段を選択する(視点(x), &[チャンク座標::new(0, 0)], &mut 受け皿);
    受け皿[0].1
}
