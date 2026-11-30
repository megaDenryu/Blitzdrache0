//! シーンビュー4つのGPU時間を計測する起動の語と、計測フォルダーの引数を読む。

use blitz_editor_core::ルートの生成Error;
use thiserror::Error;

use crate::シーンビュー4つのgpu時間の計測def::計測フォルダー;

const シーンビュー4つのGPU時間の計測の語: &str = "--four-views-gpu-time";

pub(crate) fn 計測の語か(最初の語: Option<&str>) -> bool {
    最初の語 == Some(シーンビュー4つのGPU時間の計測の語)
}

/// 起動の指定のreadErrorとは、GPU時間の計測の引数を読めなかった理由のことである。
#[derive(Debug, Error)]
pub(crate) enum 起動の指定のreadError {
    #[error("{シーンビュー4つのGPU時間の計測の語} の後に、計測がファイルを新しく作るフォルダーのディレクトリが無い")]
    計測フォルダーが無い,
    #[error("計測フォルダーを作れない: {0}")]
    計測フォルダーを作れない(ルートの生成Error),
    #[error("計測フォルダーの後に余分な引数「{0}」を受け取った")]
    余分な引数(String),
}

pub(crate) fn try_parse計測フォルダー(mut 残り: impl Iterator<Item = String>) -> Result<計測フォルダー, 起動の指定のreadError> {
    let フォルダー = match 残り.next().map(計測フォルダー::from起動の引数) {
        None | Some(Err(ルートの生成Error::空である)) => return Err(起動の指定のreadError::計測フォルダーが無い),
        Some(Err(理由)) => return Err(起動の指定のreadError::計測フォルダーを作れない(理由)),
        Some(Ok(フォルダー)) => フォルダー,
    };
    match 残り.next() {
        Some(余り) => Err(起動の指定のreadError::余分な引数(余り)),
        None => Ok(フォルダー),
    }
}
