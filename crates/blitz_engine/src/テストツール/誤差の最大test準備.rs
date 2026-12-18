//! @explain 許容差を持つ回帰テストが共有する準備。誤差の列から最大を取る。

/// @explain @external 誤差の列の最大。1つでも非数があれば非数を返す。`f32::max` は非数を無視するため、使うと非数の誤差が素通りして検査が通る。
pub(crate) fn calc最大の誤差(誤差の列: impl IntoIterator<Item = f32>) -> f32 {
    誤差の列.into_iter().fold(0.0, |最大, 誤差| if 最大.is_nan() || 誤差.is_nan() { f32::NAN } else { 最大.max(誤差) })
}

/// @explain 倍精度の誤差の列の最大。1つでも非数があれば非数を返す。
pub(crate) fn calc倍精度の最大の誤差(誤差の列: impl IntoIterator<Item = f64>) -> f64 {
    誤差の列.into_iter().fold(0.0, |最大, 誤差| if 最大.is_nan() || 誤差.is_nan() { f64::NAN } else { 最大.max(誤差) })
}
