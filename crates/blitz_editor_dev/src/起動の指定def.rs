//! このモジュールは、シーンビュー4つのGPU時間を計測する起動の語を見分け、その後ろの計測フォルダーの引数を解析する。

#[path = "起動の指定def/画面の自動テストの計画def.rs"]
mod 画面の自動テストの計画def;

use blitz_editor_core::ルートの生成Error;
use thiserror::Error;

use crate::シーンビュー4つのgpu時間の計測def::計測フォルダー;

const シーンビュー4つのGPU時間の計測の語: &str = "--four-views-gpu-time";
/// 画面の自動テストの語とは、画面の自動テストの起動を選ぶ引数 `--screen-check` を表す定数のことである。
const 画面の自動テストの語: &str = "--screen-check";

pub(crate) fn 計測の語か(最初の語: Option<&str>) -> bool {
    最初の語 == Some(シーンビュー4つのGPU時間の計測の語)
}

/// 計測の引数のparseErrorとは、GPU時間の計測の語の後の引数を解析できなかった理由のことである。
#[derive(Debug, Error)]
pub(crate) enum 計測の引数のparseError {
    #[error("{シーンビュー4つのGPU時間の計測の語} の後に、計測がファイルを新しく作るフォルダーのディレクトリが無い")]
    計測フォルダーの引数が無い,
    #[error("計測フォルダーを作れない: {0}")]
    計測フォルダーを作れない(ルートの生成Error),
    #[error("計測フォルダーの後に余分な引数「{0}」を受け取った")]
    余分な引数(String),
}

pub(crate) fn try_parse計測の語の後の引数(mut 計測の語の後の引数: impl Iterator<Item = String>) -> Result<計測フォルダー, 計測の引数のparseError> {
    let フォルダー = match 計測の語の後の引数.next().map(計測フォルダー::from起動の引数) {
        None | Some(Err(ルートの生成Error::空である)) => return Err(計測の引数のparseError::計測フォルダーの引数が無い),
        Some(Err(理由)) => return Err(計測の引数のparseError::計測フォルダーを作れない(理由)),
        Some(Ok(フォルダー)) => フォルダー,
    };
    match 計測の語の後の引数.next() {
        Some(余分な引数) => Err(計測の引数のparseError::余分な引数(余分な引数)),
        None => Ok(フォルダー),
    }
}
