//! @explain エンジンのバージョンを読めなかった理由。画面には「エンジンのバージョンが分からない」と理由を出す(画面の文は U1 が `画面に出す理由` の実装で書く)。

use super::{gitの標準出力のreadError, エンジンのコミットの生成Error};

#[derive(Debug, thiserror::Error)]
pub(crate) enum エンジンのバージョンのreadError {
    #[error("engine/ のサブモジュールを取り出していない")]
    エンジンを取り出していない,
    #[error("プロジェクトのフォルダーが git のリポジトリでない")]
    gitのリポジトリでない,
    #[error("git を呼べなかった: {0}")]
    gitを呼べない(#[from] gitの標準出力のreadError),
    #[error("git が出したコミットの表記が読めない: {0}")]
    コミットが読めない(#[from] エンジンのコミットの生成Error),
    #[error("git が出したコミットの数が読めない: {0}")]
    番号が読めない(#[from] std::num::ParseIntError),
    #[error("エンジンのリポジトリに origin/main が無い(一度も取っていない)")]
    最新が無い,
}
