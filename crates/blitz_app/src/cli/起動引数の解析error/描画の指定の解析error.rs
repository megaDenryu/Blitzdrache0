//! @explain 描画の指定(露出・ブレンド・描画対象数・深度プリパス・ライティング・影)の引数の解析で返す型付きエラー。

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum 描画の指定の解析Error {
    #[error("--object-count引数が不正だった: {0}")]
    描画対象数不正(String),
    #[error("--exposure引数が不正だった: {0}")]
    露出不正(String),
    #[error("--blend引数が不正だった: {0}")]
    ブレンド不正(String),
    #[error("--depth-prepass引数が不正だった: {0}")]
    深度プリパス方式不正(String),
    #[error("--local-light-count引数が不正だった: {0}")]
    局所光の件数不正(String),
    #[error("--point-light-shadow-count引数が不正だった: {0}")]
    影を落とす灯の件数不正(String),
    #[error("--shadow-resolution引数が不正だった: {0}")]
    影の一辺解像度不正(String),
    #[error("--caster-margin引数が不正だった: {0}")]
    キャスター余白不正(String),
    #[error("--max-shadow-distance引数が不正だった: {0}")]
    最大影距離不正(String),
    #[error("--shadow-caster-range引数が不正だった: {0}")]
    影の視距離不正(String),
    #[error("--lod-probe-step引数が不正だった: {0}")]
    LOD探査刻み不正(String),
}
