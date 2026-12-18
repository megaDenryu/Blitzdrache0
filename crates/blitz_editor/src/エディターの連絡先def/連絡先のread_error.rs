//! @explain エディターの連絡先を読めなかった理由。

use blitz_editor_core::{プロジェクトの識別子の生成Error, 保存の形のバージョンの確認Error};
use blitz_editor_gateway::ポート番号の生成Error;
use blitz_form_version_json::JSONのparseError;

use crate::連絡先のファイルdef::連絡先のファイルのreadError;

/// @explain @contract 連絡先のreadErrorとは、エディターの連絡先のファイルを読めなかった理由のことである。ファイルを読めない(無い・読めない)・内容が壊れている・保存の形のバージョンで断った、を分ける。
/// 連絡先のファイルを読めないは、少し待って読み直せば読めるようになりうる理由であり、読み直しは `連絡先のファイル` が行う。内容の誤りと保存の形のバージョンの断りは、待っても変わらない。
/// 識別子が使えないと、ポート番号が使えないは、内容がJSONとして読めても、識別子の表記かポートの番号が決まりに合わないときである。ランチャーの連絡先は識別子を持たないため、ランチャーの連絡先のreadErrorは識別子が使えないを持たない。
#[derive(Debug, thiserror::Error)]
pub(crate) enum 連絡先のreadError {
    #[error("エディターの連絡先のファイルを読めない: {0}")]
    連絡先のファイルを読めない(#[from] 連絡先のファイルのreadError),
    #[error(".blitz-editor-running.json の内容が壊れている: {0}")]
    内容が壊れている(#[from] JSONのparseError),
    #[error(".blitz-editor-running.json の識別子が使えない: {0}")]
    識別子が使えない(#[from] プロジェクトの識別子の生成Error),
    #[error(".blitz-editor-running.json のポート番号が使えない: {0}")]
    ポート番号が使えない(#[from] ポート番号の生成Error),
    #[error(".blitz-editor-running.json の保存の形のバージョンが合わない: {0}")]
    バージョン不一致(#[from] 保存の形のバージョンの確認Error),
}
