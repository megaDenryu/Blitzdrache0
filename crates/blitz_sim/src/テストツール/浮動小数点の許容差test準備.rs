//! @rejected @explain 許容差を持つ比較が共有する部品: 非数を失敗に数える判定と、非数を伝える最大の誤差。
//! `誤差 > 許容差` を失敗にする形と `f32::max` で最大を集める形は、非数を素通りさせるため使わない。

use std::cmp::Ordering;

/// @explain 誤差が許容差未満でなければ真を返す。非数は許容差未満ではないので真になる。
pub(crate) fn 許容差を超えたか<T: PartialOrd>(誤差: T, 許容差: T) -> bool {
    !matches!(誤差.partial_cmp(&許容差), Some(Ordering::Less))
}

/// @explain 誤差の最大を返す。1つでも非数があれば非数を返す。空なら0を返す。
pub(crate) fn 最大の誤差(誤差一覧: &[f32]) -> f32 {
    let mut 最大 = 0.0f32;
    for 誤差 in 誤差一覧 {
        if 誤差.is_nan() {
            return f32::NAN;
        }
        最大 = 最大.max(*誤差);
    }
    最大
}
