//! 木の一覧のパネルが、glTF ファイルの取り込みを断る理由。

use blitz_editor_view::外部の参照の読み込みError;
use blitz_gltf_import::{シーンの取り込みError, 取り込みのコマンドの生成Error};

/// 選んだglTFファイルの取り込みErrorとは、シーン・外部の参照を読めないか、取り込みのコマンドを組めない理由のことである。
#[derive(Debug, thiserror::Error)]
pub enum 選んだglTFファイルの取り込みError {
    /// 渡された求めには、glTF の取り込み先が無い。
    #[error("glTF を取り込む要求がありません。")]
    取り込みの求めが無い,
    /// 指したプレハブを開いているファイルの管理で見つけられない。
    #[error("取り込み先のプレハブを開いていません。")]
    対象のプレハブが無い,
    /// glTF のシーンを読めない。
    #[error(transparent)]
    シーン(#[from] シーンの取り込みError),
    /// 外部の参照を読めない。
    #[error("参照「{表記}」を読めませんでした。{理由}")]
    参照 {
        /// ファイルに書かれた参照の表記。
        表記: String,
        /// 読み込みを断った理由。
        #[source]
        理由: 外部の参照の読み込みError,
    },
    /// 取り込みのコマンドを組めない。
    #[error(transparent)]
    コマンド(#[from] 取り込みのコマンドの生成Error),
}
