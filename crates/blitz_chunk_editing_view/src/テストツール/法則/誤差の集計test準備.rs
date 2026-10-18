//! 誤差の最大と最小を集める関数。非数(NaN)が1つでも混ざれば非数を返し、`f64::max` や `f64::min` のように非数を無視して検査を素通りさせない。

pub(super) fn 最大の誤差(誤差の並び: impl IntoIterator<Item = f64>) -> f64 {
    誤差の並び.into_iter().fold(0.0, |最大, 誤差| if 最大.is_nan() || 誤差.is_nan() { f64::NAN } else { 最大.max(誤差) })
}

pub(super) fn 最大の単精度の誤差(誤差の並び: impl IntoIterator<Item = f32>) -> f32 {
    誤差の並び.into_iter().fold(0.0, |最大, 誤差| if 最大.is_nan() || 誤差.is_nan() { f32::NAN } else { 最大.max(誤差) })
}

pub(super) fn 最小の値(値の並び: impl IntoIterator<Item = f64>) -> f64 {
    値の並び.into_iter().fold(f64::INFINITY, |最小, 値| if 最小.is_nan() || 値.is_nan() { f64::NAN } else { 最小.min(値) })
}
