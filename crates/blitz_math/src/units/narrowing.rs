//! @explain @purpose @external 単位を持たない倍精度の量を単精度へ狭める境界。標準ライブラリはf64からf32への型付き変換を持たないため、
//! glamのベクタ縮小を1成分に使う。単位を持つ量の縮小(`大域秒`の秒への縮小等)はそれぞれの型が持ち、
//! ここが受けるのは割合のように次元を持たない量だけである。

use glam::DVec3;

use super::単位変換Error;

/// @explain @contract 有限でない入力と、表現範囲を超えて無限大になった結果を型付きエラーにする。
pub fn try_to単精度の無次元量(値: f64) -> Result<f32, 単位変換Error> {
    if !値.is_finite() {
        return Err(単位変換Error::非有限値);
    }
    let 狭めた値 = DVec3::splat(値).as_vec3().x;
    if !狭めた値.is_finite() {
        return Err(単位変換Error::単精度範囲外);
    }
    Ok(狭めた値)
}
