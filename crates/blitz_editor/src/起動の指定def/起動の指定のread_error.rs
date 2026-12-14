//! 起動の引数を読めない理由の型。引数の解釈から、エラーの表示を分ける。

use super::{プロジェクトを指定する語, 読み上げ対応を求める語};
use crate::エディターの起動の仕方def::ブリッツランチャーの語;
use blitz_editor_core::ルートの生成Error;
use blitz_editor_gateway::ポート番号の生成Error;
use thiserror::Error;

/// 起動の指定のreadErrorとは、起動の引数をエディターが読めなかった理由のことである。
#[derive(Debug, Error)]
pub(crate) enum 起動の指定のreadError {
    #[error(
        "知らない起動の引数「{0}」を受け取った。受け付けるのは --headless <プロジェクトフォルダー> [番号] [--autosave] と {プロジェクトを指定する語} <プロジェクトフォルダー> [{読み上げ対応を求める語}] と {ブリッツランチャーの語} だけである。引数なしもブリッツランチャーを開く"
    )]
    知らない引数(String),
    #[error("--headless の後に、プロジェクトフォルダーが無い")]
    画面なしの後のプロジェクトフォルダーが無い,
    #[error("--project の後にプロジェクトフォルダーが無い")]
    プロジェクト指定の後のプロジェクトフォルダーが無い,
    #[error("プロジェクトフォルダーを作れない: {0}")]
    プロジェクトフォルダーを作れない(ルートの生成Error),
    #[error("--headless の後の「{0}」をポート番号として読めない")]
    ポート番号を読めない(String),
    #[error(transparent)]
    ポート番号に使えない(#[from] ポート番号の生成Error),
}
