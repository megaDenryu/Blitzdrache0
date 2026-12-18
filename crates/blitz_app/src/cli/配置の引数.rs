//! @explain @contract 世界とカメラの配置をずらす起動引数の解析と、その設定。
//! CLI層でこのファイルだけが数学DDDの位置の語彙(大域ワールド位置・メートル)を扱い、他の値引数は経路・件数・モードを扱う。
//! 触れる引数は`--global-offset`と`--camera-nudge`と`--camera-pitch`と`--camera-yaw`の4つに限る。

use std::slice::Iter;

use blitz_math::{メートル, ラジアン, 大域メートル, 大域ワールド位置};

use super::値の引数::try_次の値を読む;
use super::時刻と配置の指定の解析Error;

/// @explain @purpose 世界全体とカメラへ加える平行移動。原点移動不変性の検査は、km級の大域ずらし量で描画が一致することと、
/// 微小なカメラずれで描画が実際に変わることの両方を測るため、この2つを組にして扱う。
///
/// - `カメラ俯角差分`: 負で視線が上を向く。空の検収は地平線より上の空を画面へ入れる必要があり、見下ろす既定の構図では上向きの成分が1つも入らない。
/// - `カメラ方位差分`: 太陽円盤の画素検収は低い太陽を画面へ入れる必要があり、俯角だけでは東西の向きを選べない。
pub(crate) struct 平行移動起動設定 {
    pub(crate) 大域ずらし量: 大域ワールド位置, // --global-offset <x> <y> <z>。既定は原点
    pub(crate) カメラずれ: メートル,           // --camera-nudge <メートル>。カメラの注視点と視点をX方向へずらす量。既定は0
    pub(crate) カメラ俯角差分: ラジアン,       // --camera-pitch <度>。シーン既定の姿勢へさらに加える俯角。既定は0
    pub(crate) カメラ方位差分: ラジアン,       // --camera-yaw <度>。シーン既定の姿勢へさらに加える方位角。既定は0
}

impl Default for 平行移動起動設定 {
    fn default() -> Self {
        Self {
            大域ずらし量: 大域ワールド位置::原点(),
            カメラずれ: メートル::new(0.0),
            カメラ俯角差分: ラジアン::new(0.0),
            カメラ方位差分: ラジアン::new(0.0),
        }
    }
}

/// @explain @purpose `--global-offset <x> <y> <z>`の3成分を読む。軸ごとに違う値を与えられるため、軸の取り違えが同値の置換に化けない。
pub(super) fn try_大域ずらし量の引数を処理する(引数: &mut Iter<String>) -> Result<大域ワールド位置, 時刻と配置の指定の解析Error> {
    let mut 成分 = [0.0_f64; 3];
    for 保存先 in &mut 成分 {
        let 値 = try_次の値を読む(引数, "--global-offset", 時刻と配置の指定の解析Error::大域ずらし量不正)?;
        let 数 = 値.parse::<f64>().map_err(|_| 時刻と配置の指定の解析Error::大域ずらし量不正(値.clone()))?;
        if !数.is_finite() {
            return Err(時刻と配置の指定の解析Error::大域ずらし量不正(format!("有限値でない: {値}")));
        }
        *保存先 = 数;
    }
    let [x, y, z] = 成分.map(大域メートル::new);
    Ok(大域ワールド位置::new(x, y, z))
}

/// @explain @purpose `--camera-pitch <度>`の値を読む。シーンごとの初期姿勢へ加える俯角であり、空を画面へ入れるために使う。
pub(super) fn try_カメラ俯角の引数を処理する(引数: &mut Iter<String>) -> Result<ラジアン, 時刻と配置の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--camera-pitch", 時刻と配置の指定の解析Error::カメラ俯角不正)?;
    let 度 = 値.parse::<f32>().map_err(|_| 時刻と配置の指定の解析Error::カメラ俯角不正(値.clone()))?;
    if !度.is_finite() || 度.abs() > 90.0 {
        return Err(時刻と配置の指定の解析Error::カメラ俯角不正(format!("有限かつ絶対値90度以下でない: {値}")));
    }
    Ok(ラジアン::度から(度))
}

/// @explain @purpose `--camera-yaw <度>`の値を読む。シーンごとの初期姿勢へ加える方位角であり、太陽を画面へ入れるために使う。
pub(super) fn try_カメラ方位の引数を処理する(引数: &mut Iter<String>) -> Result<ラジアン, 時刻と配置の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--camera-yaw", 時刻と配置の指定の解析Error::カメラ方位不正)?;
    let 度 = 値.parse::<f32>().map_err(|_| 時刻と配置の指定の解析Error::カメラ方位不正(値.clone()))?;
    if !度.is_finite() || 度.abs() > 360.0 {
        return Err(時刻と配置の指定の解析Error::カメラ方位不正(format!("有限かつ絶対値360度以下でない: {値}")));
    }
    Ok(ラジアン::度から(度))
}

/// @explain @purpose `--camera-nudge <メートル>`の値を読む。カメラだけを既知量ずらし、描画が実際に変わることを測るための平行移動である。
pub(super) fn try_カメラずれの引数を処理する(引数: &mut Iter<String>) -> Result<メートル, 時刻と配置の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--camera-nudge", 時刻と配置の指定の解析Error::カメラずれ不正)?;
    let ずれ = 値.parse::<f32>().map_err(|_| 時刻と配置の指定の解析Error::カメラずれ不正(値.clone()))?;
    if !ずれ.is_finite() {
        return Err(時刻と配置の指定の解析Error::カメラずれ不正(format!("有限値でない: {値}")));
    }
    Ok(メートル::new(ずれ))
}
