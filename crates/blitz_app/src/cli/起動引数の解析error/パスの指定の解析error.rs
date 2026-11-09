//! 置き場(シェーダーの入口・アセット置き場)の引数の解析で返す型付きエラー。

use thiserror::Error;

#[derive(Debug, Error)]
pub(crate) enum 置き場の指定の解析Error {
    #[error("--shader-source引数が不正だった: {0}")]
    シェーダーソース不正(String),
    #[error("--asset-root引数が不正だった: {0}")]
    アセットルート不正(String),
    #[error("{選択肢}を渡さなかったため既定置き場を導こうとしたが、導けなかった。{選択肢}で置き場を渡す: {理由}")]
    既定置き場を導けない {
        選択肢: &'static str, 理由: crate::ゲームの既定置き場def::既定置き場を導けない理由
    },
}
