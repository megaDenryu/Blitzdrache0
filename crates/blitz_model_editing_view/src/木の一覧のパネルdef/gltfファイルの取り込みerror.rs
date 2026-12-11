//! 木の一覧のパネルが、glTF ファイルの取り込みを断る理由。

use blitz_editor_view::外部の参照の読み込みError;
use blitz_gltf_import::{シーンの取り込みError, 取り込みのコマンドの生成Error};

/// 選んだglTFファイルの取り込みErrorとは、シーン・外部の参照を読めないか、取り込みのコマンドを組めない理由のことである。
#[derive(Debug, thiserror::Error)]
pub(super) enum 選んだglTFファイルの取り込みError {
    #[error(transparent)]
    シーン(#[from] シーンの取り込みError),
    #[error("参照「{表記}」を読めなかった: {理由}")]
    参照 {
        表記: String,
        #[source]
        理由: 外部の参照の読み込みError,
    },
    #[error(transparent)]
    コマンド(#[from] 取り込みのコマンドの生成Error),
}
