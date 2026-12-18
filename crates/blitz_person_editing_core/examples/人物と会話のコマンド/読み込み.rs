//! @purpose @explain 人物のフォルダーを読む入口。読む処理と検査は `人物のフォルダー::try_read` が持ち、ここは呼ぶだけである。進行の定義のファイルの場所を指す入口も持つ。

use blitz_editor_core::プロジェクトフォルダー;
use blitz_file::絶対ディレクトリパス;
use blitz_person_editing_core::{人物のフォルダー, 人物のフォルダーのreadError, 読んだ人物のフォルダー};
use blitz_progress_editing_core::進行のフォルダー;

pub(super) fn try_読む(プロジェクト: &絶対ディレクトリパス) -> Result<読んだ人物のフォルダー, 人物のフォルダーのreadError> {
    人物のフォルダー::fromプロジェクトフォルダー(&プロジェクトフォルダー::new(プロジェクト.clone())).try_read()
}

/// @explain この関数は、プロジェクトフォルダーの進行の定義のファイルの場所を指す値を作る。ファイルは読まない。
pub(super) fn 進行のフォルダーを指す(プロジェクト: &絶対ディレクトリパス) -> 進行のフォルダー {
    進行のフォルダー::fromプロジェクトフォルダー(&プロジェクトフォルダー::new(プロジェクト.clone()))
}
