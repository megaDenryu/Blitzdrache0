//! @explain @purpose @coupled @see フリックと倍精度の変換: 時間差のフリックの整数と、秒と割合を計算するための倍精度の小数の間の変換。
//! ワークスペースが数値の `as` キャストを禁じているため、整数から倍精度へは上下32ビットに分けて足し、倍精度から整数へはビットの重みを大きい側から差し引いて組み立てる。
//! 前例: `crates/blitz_editor_view/src/時間軸の部品/フリックと倍精度の変換.rs`(画面の計算の側の同型の変換)。

use blitz_math::try_to単精度の無次元量;

/// @contract @purpose 扱えるフリックの個数の絶対値の上限。2 の 62 乗であり、倍精度で厳密に表せる。64ビットの整数の上限の半分にしてあり、上限の内側の2つの値の和と差は、両方が上限ちょうどのときを除いて64ビットの整数に収まる。
pub(super) const 扱えるフリック数の絶対値の上限: i64 = 1 << 62;

/// @explain @contract フリックの整数を倍精度の小数にする。絶対値が 2 の 53 乗を超えるときだけ丸めが入る。
pub(super) fn to倍精度の小数(フリック: i64) -> f64 {
    let 上 = match i32::try_from(フリック >> 32) {
        Ok(上) => 上,
        Err(_) => unreachable!("i64 を 32 ビット右へずらした値は i32 に収まる"),
    };
    let 下 = match u32::try_from(フリック & 0xFFFF_FFFF) {
        Ok(下) => 下,
        Err(_) => unreachable!("下位32ビットだけを残した非負の値は u32 に収まる"),
    };
    f64::from(上) * 4_294_967_296.0 + f64::from(下)
}

/// @explain @contract 倍精度の値を単精度へ狭める。非数(区間の長さが0で経過も0のときの、0を0で割った値)はそのまま非数として返し、範囲を超える値は同じ符号の無限大にする。呼び手が区間内の割合の確認で断る。
pub(super) fn to単精度の小数(値: f64) -> f32 {
    if 値.is_nan() {
        return f32::NAN;
    }
    match try_to単精度の無次元量(値) {
        Ok(狭めた値) => 狭めた値,
        Err(_) if 値 > 0.0 => f32::INFINITY,
        Err(_) => f32::NEG_INFINITY,
    }
}

/// @explain @contract 倍精度の小数を、最も近いフリックの整数にする。有限でないか、丸めた値の絶対値が 2 の 62 乗を超えるときは `None` を返す。
pub(super) fn try_toフリック数(値: f64) -> Option<i64> {
    let 丸めた値 = 値.round();
    if !丸めた値.is_finite() || 丸めた値.abs() > to倍精度の小数(扱えるフリック数の絶対値の上限) {
        return None;
    }
    let mut 残り = 丸めた値.abs();
    let mut 整数 = 0_i64;
    for ビット in (0_i32..63).rev() {
        let 重み = 2.0_f64.powi(ビット);
        if 残り >= 重み {
            整数 |= 1_i64 << ビット;
            残り -= 重み;
        }
    }
    Some(if 丸めた値 < 0.0 { -整数 } else { 整数 })
}
