//! 4行4列の列優先行列を読む。描画対象の配置とジョイントの逆バインド行列が同じ並びを使う。

use super::super::super::アセットの実行時形式の読み書きError;
use super::super::bytes::読取位置;

pub(in crate::asset::runtime_format::scene) fn try_行列を読む(入力: &mut 読取位置<'_>) -> Result<[[f32; 4]; 4], アセットの実行時形式の読み書きError> {
    Ok([
        [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?],
        [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?],
        [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?],
        [入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?, 入力.try_f32()?],
    ])
}
