//! 配置情報のコマンドの生成Error: 選んでいる配置情報への変更(欄の変更・Transform・名前)から世界のファイルのコマンドを作れない理由。画面はこの文をお知らせの帯へ出し、履歴に積まない。

use blitz_design::{MValueObject, M不変Data};

use crate::{世界のファイルのコマンドの確認Error, 配置情報の欄の適用Error};

/// 配置情報のコマンドの生成Errorとは、配置情報への変更から世界のファイルのコマンドを作れない理由のことである。
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum 配置情報のコマンドの生成Error {
    /// 選んでいる配置情報が、今の世界のファイルに無い。
    #[error("選んでいる配置情報が世界のファイルに無い")]
    選んでいる配置情報が無い,
    /// 欄の変更を配置情報の値へ適用できない。
    #[error(transparent)]
    欄の適用(#[from] 配置情報の欄の適用Error),
    /// 作ったコマンドが、その種類のコマンドの確かめを通らない。
    #[error(transparent)]
    コマンドの確認(#[from] 世界のファイルのコマンドの確認Error),
}

impl M不変Data for 配置情報のコマンドの生成Error {}
impl MValueObject for 配置情報のコマンドの生成Error {}
