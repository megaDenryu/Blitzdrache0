//! @explain 時刻と世界・カメラの配置の指定の引数の解析で返す型付きエラー。

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum 時刻と配置の指定の解析Error {
    #[error("--time-of-day引数が不正だった: {0}")]
    一日内時刻不正(String),
    #[error("--time-scale引数が不正だった: {0}")]
    時間倍率不正(String),
    #[error("--global-offset引数が不正だった: {0}")]
    大域ずらし量不正(String),
    #[error("--camera-nudge引数が不正だった: {0}")]
    カメラずれ不正(String),
    #[error("--camera-pitch引数が不正だった: {0}")]
    カメラ俯角不正(String),
    #[error("--camera-yaw引数が不正だった: {0}")]
    カメラ方位不正(String),
}
