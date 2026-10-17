//! チャンク編集のパネルが求める操作の変換Error: パネルが求める操作を世界のファイルのコマンドへ変換できない理由。画面はこの文をお知らせの帯へ出し、履歴に積まない。
//! 配置情報の欄を変える操作の理由と、建物と散布の操作の理由は原因の型が違うため、操作の種類ごとの選択肢で包む。配置情報と無関係な操作の失敗を配置情報の理由の型へ入れないためである。

use blitz_chunk_editing_core::{世界のファイルのコマンドの確認Error, 配置情報のコマンドの生成Error};
use blitz_design::{MValueObject, M不変Data};

/// チャンク編集のパネルが求める操作の変換Errorとは、パネルが求める操作を世界のファイルのコマンドへ変換できない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum チャンク編集のパネルが求める操作の変換Error {
    /// インスペクターの配置情報の欄の変更を、世界のファイルのコマンドへ変換できない。
    #[error(transparent)]
    配置情報の欄の変更(#[from] 配置情報のコマンドの生成Error),
    /// 建物と散布の操作が作ったコマンドが、その種類のコマンドの確かめを通らない。
    #[error(transparent)]
    建物と散布の操作(#[from] 世界のファイルのコマンドの確認Error),
}

impl M不変Data for チャンク編集のパネルが求める操作の変換Error {}
impl MValueObject for チャンク編集のパネルが求める操作の変換Error {}
