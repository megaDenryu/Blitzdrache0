//! エディターの連絡先を読めなかった理由。

use blitz_editor_core::{プロジェクトの識別子の生成Error, 保存の形の版の確認Error};
use blitz_editor_gateway::ポート番号の生成Error;

/// 連絡先のreadErrorとは、エディターの連絡先のファイルを読めなかった理由のことである。無い・読めない・内容が壊れている・版で断った、を分ける。
/// 識別子が使えないと、ポート番号が使えないは、内容がJSONとして読めても、識別子の表記かポートの番号が決まりに合わないときである。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 連絡先のreadError {
    #[error(".blitz-editor-running.json が無い")]
    連絡先が無い,
    #[error(".blitz-editor-running.json を読めない: {0}")]
    ファイルを読めない(std::io::Error),
    #[error(".blitz-editor-running.json の内容が壊れている: {0}")]
    内容が壊れている(#[from] serde_json::Error),
    #[error(".blitz-editor-running.json の識別子が使えない: {0}")]
    識別子が使えない(#[from] プロジェクトの識別子の生成Error),
    #[error(".blitz-editor-running.json のポート番号が使えない: {0}")]
    ポート番号が使えない(#[from] ポート番号の生成Error),
    #[error(".blitz-editor-running.json の版を読めない: {0}")]
    版が読める範囲外(#[from] 保存の形の版の確認Error),
}

impl 連絡先のreadError {
    /// 少し待ってから読み直せば、読めるようになりうるか。起動の途中で、ロックを取ってから連絡先を書くまでの間に重なったときは、無い・読めないのどちらかになる。内容の誤りと版の断りは、待っても変わらない。
    pub(crate) fn 待てば読めるようになりうるか(&self) -> bool {
        match self {
            Self::連絡先が無い | Self::ファイルを読めない(_) => true,
            Self::内容が壊れている(_) | Self::識別子が使えない(_) | Self::ポート番号が使えない(_) | Self::版が読める範囲外(_) => false,
        }
    }
}
