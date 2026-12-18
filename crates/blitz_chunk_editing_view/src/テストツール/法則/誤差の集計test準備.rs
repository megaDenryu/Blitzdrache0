//! @proof @contract @rejected 誤差の上限を導くための単精度の丸めの単位と、誤差を集めて比べる関数。
//! 最大と最小を集める関数は、非数(NaN)が1つでも混ざれば非数を返し、`f64::max` や `f64::min` のように非数を無視して検査を素通りさせない。
//! 誤差の上限は、交差や投影の計算の各演算が単精度で丸まると置いて導く。1回の四則演算か平方根の丸めの相対の誤差は単精度の丸めの単位以下であり、標準ライブラリの三角関数は1回につき1刻み(相対で丸めの単位の2倍)と置く。

use blitz_math::ワールド;

use crate::倍精度の向き;

/// @proof 単精度の1回の丸めの相対の誤差の上限(2^-24)。`f32::EPSILON` の半分である。
pub(super) const 単精度の丸めの単位: f32 = f32::EPSILON / 2.0;
/// @proof 単精度の丸めの単位(2^-24)を倍精度の数で表した値。
pub(super) const 倍精度で表した単精度の丸めの単位: f64 = 1.0 / 16_777_216.0;
/// @proof 倍精度で長さを1に直した2つの向きの内積の1からの差を、倍精度で求めるときの丸めの上限。正規化2回で積へ 3×2^-53、3つの積と2つの和で 5×2^-53 の、合わせて 8×2^-53 である。
pub(super) const 倍精度で求めた内積の1からの差の丸めの上限: f64 = 4.0 * f64::EPSILON;

pub(super) fn calc最大の誤差(誤差list: impl IntoIterator<Item = f64>) -> f64 {
    誤差list.into_iter().fold(0.0, |最大, 誤差| if 最大.is_nan() || 誤差.is_nan() { f64::NAN } else { 最大.max(誤差) })
}

pub(super) fn calc最大の単精度の誤差(誤差list: impl IntoIterator<Item = f32>) -> f32 {
    誤差list.into_iter().fold(0.0, |最大, 誤差| if 最大.is_nan() || 誤差.is_nan() { f32::NAN } else { 最大.max(誤差) })
}

// @contract 負の値も含む一覧の最大。一覧が空なら負の無限大である。
pub(super) fn calc最大の単精度の値(値list: impl IntoIterator<Item = f32>) -> f32 {
    値list.into_iter().fold(f32::NEG_INFINITY, |最大, 値| if 最大.is_nan() || 値.is_nan() { f32::NAN } else { 最大.max(値) })
}

pub(super) fn calc最小の値(値list: impl IntoIterator<Item = f64>) -> f64 {
    値list.into_iter().fold(f64::INFINITY, |最小, 値| if 最小.is_nan() || 値.is_nan() { f64::NAN } else { 最小.min(値) })
}

// @proof @contract 2つの向きを倍精度で長さ1に直し直してから求めた、内積の1からの差。角度のずれ δ に対して δ²/2 であり、向きの長さの丸めの誤差を含まない。どちらかを長さ1に直せなければ非数である。
pub(super) fn calc長さを1に直した向きの内積の1からの差(実際: 倍精度の向き<ワールド>, 期待: 倍精度の向き<ワールド>) -> f64 {
    let 長さを1に直す = |向き: 倍精度の向き<ワールド>| 向き.長さ1の変位().正規化する().map(|直した| 直した.長さ1の変位());
    match (長さを1に直す(実際), 長さを1に直す(期待)) {
        (Some(実際), Some(期待)) => 1.0 - 実際.内積(期待),
        _ => f64::NAN,
    }
}
