//! @explain 木の一覧のパネルが、glTF ファイルの取り込みを断る理由。

use blitz_editor_view::外部の参照の読み込みError;
use blitz_gltf_import::{シーンの取り込みError, 取り込みのコマンドの生成Error};

#[derive(Debug, thiserror::Error)]
pub enum 選んだglTFファイルの取り込みError {
    #[error("glTF を取り込む要求がありません。")]
    取り込みの求めが無い,
    /// @explain 指したプレハブを開いているファイルの管理で見つけられない。
    #[error("取り込み先のプレハブを開いていません。")]
    対象のプレハブが無い,
    #[error(transparent)]
    シーン(#[from] シーンの取り込みError),
    #[error("参照「{表記}」を読めませんでした。{理由}")]
    参照 {
        表記: String,
        #[source]
        理由: 外部の参照の読み込みError,
    },
    #[error(transparent)]
    コマンド(#[from] 取り込みのコマンドの生成Error),
}
