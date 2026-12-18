//! @explain @contract 時刻に関する値引数の解析と、その設定。CLI層でこのファイルだけが時刻の語彙(一日内の秒・時間倍率)を扱う。
//! 触れる引数は`--time-of-day`と`--time-scale`の2つに限る。

use std::slice::Iter;

use blitz_engine::time::時間倍率;
use blitz_math::大域秒;

use super::値の引数::try_次の値を読む;
use super::時刻と配置の指定の解析Error;

/// @explain `--time-of-day <秒>`の値を読む。一日の始まりからの秒であり、一日の長さを超える値は翌日以降の同じ位相を指す。
pub(super) fn try_time_of_day引数を処理する(引数: &mut Iter<String>) -> Result<大域秒, 時刻と配置の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--time-of-day", 時刻と配置の指定の解析Error::一日内時刻不正)?;
    let 秒 = 値.parse::<f64>().map_err(|_| 時刻と配置の指定の解析Error::一日内時刻不正(値.clone()))?;
    if 秒 < 0.0 {
        return Err(時刻と配置の指定の解析Error::一日内時刻不正(format!("0以上でない: {値}")));
    }
    大域秒::try_new(秒).map_err(|エラー| 時刻と配置の指定の解析Error::一日内時刻不正(format!("{値}: {エラー}")))
}

/// @contract `--time-scale <倍率>`の値を読む。指定があると時計が進み始めるため、読み戻し画像の決定性は保てなくなる。
pub(super) fn try_time_scale引数を処理する(引数: &mut Iter<String>) -> Result<時間倍率, 時刻と配置の指定の解析Error> {
    let 値 = try_次の値を読む(引数, "--time-scale", 時刻と配置の指定の解析Error::時間倍率不正)?;
    let 倍率 = 値.parse::<f64>().map_err(|_| 時刻と配置の指定の解析Error::時間倍率不正(値.clone()))?;
    時間倍率::try_new(倍率).map_err(|エラー| 時刻と配置の指定の解析Error::時間倍率不正(format!("{値}: {エラー}")))
}
