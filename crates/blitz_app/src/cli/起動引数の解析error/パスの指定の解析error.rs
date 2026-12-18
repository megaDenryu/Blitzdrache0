//! @explain パス(シェーダーの入口・アセットディレクトリ)の引数の解析で返す型付きエラー。

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum パスの指定の解析Error {
    #[error("--shader-source引数が不正だった: {0}")]
    シェーダーソース不正(String),
    #[error("--asset-root引数が不正だった: {0}")]
    アセットルート不正(String),
    #[error("{選択肢}を渡さなかったため既定パスを導こうとしたが、導けなかった。{選択肢}でパスを渡す: {理由}")]
    既定パスを導けない {
        選択肢: &'static str, 理由: crate::ゲームの既定パスdef::既定パスの導出Error
    },
}
