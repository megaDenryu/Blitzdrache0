//! @explain @purpose 個体別LODに関わる起動引数の解析。受け取るのは引数の一覧、返すのは検査済みの値である。
//! 個体別LODの引数だけをここが所有するのは、値の妥当な範囲が詳細段の閾値とヒステリシス幅の設計に結びついており、
//! ほかの引数の解析と一緒に置くと変更の理由が混ざるためである。

use std::slice::Iter;

use blitz_math::メートル;

use super::値の引数::try_次の値を読む;
use super::描画の指定の解析Error;

/// @explain @contract 個体別LODの検収でカメラを1フレームおきに前後させる刻み。0以上の有限値だけを受け取り、ヒステリシス範囲の内側かどうかは検収側が決める。
pub(super) fn try_個体別lod探査刻みの引数を処理する(引数: &mut Iter<String>) -> Result<メートル, 描画の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--lod-probe-step", 描画の指定の解析Error::LOD探査刻み不正)?;
    let 刻み = 値.parse::<f32>().map_err(|_| 描画の指定の解析Error::LOD探査刻み不正(値.clone()))?;
    if !刻み.is_finite() || 刻み < 0.0 {
        return Err(描画の指定の解析Error::LOD探査刻み不正(format!("0以上の有限値でない: {値}")));
    }
    Ok(メートル::new(刻み))
}
