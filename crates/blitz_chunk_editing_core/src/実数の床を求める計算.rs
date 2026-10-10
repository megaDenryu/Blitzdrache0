//! 倍精度の実数の床(その数以下で最大の整数)を、整数の型で求める純粋な計算。散布の候補のセルの番号と、乱数から一覧の添字を選ぶ計算が、ブラウザ版の `Math.floor` と同じ値を整数で使うためにある。
//! ワークスペースが数値の as キャストを禁じており、実数から整数への切り捨てが標準に無いため、ビットの重みを大きい側から差し引いて組み立てる。
//! 参照: `crates/blitz_chunk_editing_core/src/升目の中の位置def.rs` の同型の変換。

/// 床の絶対値の上限(2の53乗)。倍精度の実数がすべての整数を正確に表せる範囲である。
const 正確に表せる整数の上限: f64 = 9_007_199_254_740_992.0;

// 値の床を整数で求める。有限でない値と、床の絶対値が2の53乗以上の値には床が無い。
pub(crate) fn calc実数の整数の床(値: f64) -> Option<i64> {
    let 床 = 値.floor();
    if !床.is_finite() || 床.abs() >= 正確に表せる整数の上限 {
        return None;
    }
    let mut 残り = 床.abs();
    let mut 絶対値 = 0_i64;
    for ビット in (0_i32..53).rev() {
        let 重み = 1_i64 << ビット;
        let 実数の重み = 2.0_f64.powi(ビット);
        if 残り >= 実数の重み {
            絶対値 |= 重み;
            残り -= 実数の重み;
        }
    }
    Some(if 床 < 0.0 { -絶対値 } else { 絶対値 })
}

#[cfg(test)]
mod tests {
    use super::calc実数の整数の床;

    #[test]
    fn 正の数と負の数と整数の床を求める() {
        assert_eq!(calc実数の整数の床(3.7), Some(3));
        assert_eq!(calc実数の整数の床(-0.5), Some(-1));
        assert_eq!(calc実数の整数の床(-3.0), Some(-3));
        assert_eq!(calc実数の整数の床(0.0), Some(0));
        assert_eq!(calc実数の整数の床(1_234_567.999), Some(1_234_567));
    }

    #[test]
    fn 有限でない値と大きすぎる値には床が無い() {
        assert_eq!(calc実数の整数の床(f64::NAN), None);
        assert_eq!(calc実数の整数の床(f64::INFINITY), None);
        assert_eq!(calc実数の整数の床(1.0e300), None);
    }
}
