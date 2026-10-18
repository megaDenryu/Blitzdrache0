//! 倍精度の実数の床を整数で求める計算が、ブラウザ版の `Math.floor` と同じ整数を返す。

use crate::実数の床を求める計算::calc実数の整数の床;

#[test]
fn 正の数と負の数と整数の床を計算する() {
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
