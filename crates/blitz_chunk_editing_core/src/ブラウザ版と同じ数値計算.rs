//! @explain @purpose @external ブラウザ版の JavaScript の `Math.hypot` と `Math.round` を、同じ手順で求める純粋な計算。
//! ブラウザ版の計算(ブラシの距離・法線の長さ・線分の長さ・格子点への丸め・端点の一致)はこの2つを使う。Rust の `f64::hypot`(C の標準ライブラリ)は最下位のビットが、
//! `f64::round`(0.5を0から遠い側へ丸める)は負の0.5ちょうどの丸めが食い違うため、切り捨てや閾値や格子点の境目で結果を揃えるよう、同じ手順をここへ写す。
//! 参照: V8 の `src/builtins/math.tq` の `MathHypot` と `MathRound`。

/// @explain @external 有限の値の平方和の平方根を、V8 の `Math.hypot` と同じく、絶対値の最大で割ってからカハンの補正付きの和を取って求める。
pub(crate) fn ブラウザ版と同じ平方和の平方根(値list: &[f64]) -> f64 {
    let 最大 = 値list.iter().fold(0.0_f64, |最大, 値| 最大.max(値.abs()));
    if 最大 == 0.0 {
        return 0.0;
    }
    let mut 和 = 0.0;
    let mut 補正 = 0.0;
    for 値 in 値list {
        let 割った値 = 値.abs() / 最大;
        let 足す量 = 割った値 * 割った値 - 補正;
        let 仮の和 = 和 + 足す量;
        補正 = (仮の和 - 和) - 足す量;
        和 = 仮の和;
    }
    和.sqrt() * 最大
}

/// @explain @external 有限の値を、V8 の `Math.round` と同じく、最も近い整数へ丸め、ちょうど中間なら正の無限大の側へ丸めた整数の値の実数にする。
pub(crate) fn ブラウザ版と同じ四捨五入(値: f64) -> f64 {
    let 切り上げ = 値.ceil();
    if 切り上げ - 0.5 > 値 { 切り上げ - 1.0 } else { 切り上げ }
}
