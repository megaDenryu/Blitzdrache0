//! インスタンス群の配置列と境界を読む。個体1件はチャンクの基準原点からの相対のTRSであり、境界は群の包囲領域と原型の境界球である。
//! 値の検査は`個体配置`・`軸平行包囲領域`・`境界球`の生成関数が持つため、ここは並びの復元だけを行う。

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::読取位置;
use super::super::mesh_layout::個体配置長;
use crate::asset::instance::{個体配置, 境界球, 群境界, 軸平行包囲領域};

pub(in crate::asset::runtime_format::scene) fn try_配置列を読む(入力: &mut 読取位置<'_>) -> Result<Vec<個体配置>, アセットの実行時形式の読み書きError> {
    let 個体数 = 入力.try_件数(個体配置長)?;
    let mut 配置一覧 = Vec::with_capacity(個体数);
    for _ in 0..個体数 {
        let 平行移動 = [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?];
        let 回転 = [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?];
        let スケール = [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?];
        配置一覧.push(個体配置::try_new(平行移動, 回転, スケール)?);
    }
    Ok(配置一覧)
}

pub(in crate::asset::runtime_format::scene) fn try_境界を読む(入力: &mut 読取位置<'_>) -> Result<群境界, アセットの実行時形式の読み書きError> {
    let 最小 = [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?];
    let 最大 = [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?];
    let 包囲領域 = 軸平行包囲領域::try_new(最小, 最大)?;
    let 中心 = [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?];
    let 球 = 境界球::try_new(中心, 入力.try_f32()?)?;
    Ok(群境界::new(包囲領域, 球))
}
