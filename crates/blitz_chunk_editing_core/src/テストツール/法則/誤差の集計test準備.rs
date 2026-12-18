//! @explain @purpose 誤差listの最大を集める関数。非数(NaN)が1つでも混ざれば非数を返し、`f32::max` や `f64::max` のように非数を無視して検査を素通りさせない。

pub(super) fn calc最大の単精度の誤差(誤差list: impl IntoIterator<Item = f32>) -> f32 {
    誤差list.into_iter().fold(0.0, |最大, 誤差| if 最大.is_nan() || 誤差.is_nan() { f32::NAN } else { 最大.max(誤差) })
}

pub(super) fn calc最大の誤差(誤差list: impl IntoIterator<Item = f64>) -> f64 {
    誤差list.into_iter().fold(0.0, |最大, 誤差| if 最大.is_nan() || 誤差.is_nan() { f64::NAN } else { 最大.max(誤差) })
}
