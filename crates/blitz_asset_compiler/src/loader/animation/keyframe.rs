//! 時刻列・補間種別のglTF値からアセット語彙への変換。

use blitz_math::秒;

use blitz_engine::補間Kind;

use crate::error::glTFのソースの読み取りError;

/// CUBICSPLINEは判断42により型付きエラーで拒否する。
pub(super) fn try_補間種別を変換する(補間: gltf::animation::Interpolation) -> Result<補間Kind, glTFのソースの読み取りError> {
    match 補間 {
        gltf::animation::Interpolation::Linear => Ok(補間Kind::線形),
        gltf::animation::Interpolation::Step => Ok(補間Kind::ステップ),
        gltf::animation::Interpolation::CubicSpline => Err(glTFのソースの読み取りError::補間CUBICSPLINE未対応),
    }
}

pub(super) fn try_時刻列を変換する(時刻列: Vec<f32>) -> Result<Vec<秒>, glTFのソースの読み取りError> {
    Ok(時刻列.into_iter().map(秒::try_new).collect::<Result<_, _>>()?)
}
