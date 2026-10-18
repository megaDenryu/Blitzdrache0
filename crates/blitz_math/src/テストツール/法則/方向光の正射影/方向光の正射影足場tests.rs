use super::calc光源クリップ座標の誤差;

#[test]
fn 光源クリップ座標の誤差を測る() {
    let 最大 = calc光源クリップ座標の誤差().into_iter().fold(0.0_f32, |最大, 誤差| if 誤差.is_nan() { f32::NAN } else { 最大.max(誤差) });
    eprintln!("計測 crates/blitz_math/src/テストツール/法則/方向光の正射影.rs 光源クリップ座標の許容差 最大誤差 {最大:e}");
}
