//! 版付きチャンク目録のファイル1本を指す型。読むと検証済みのチャンク目録になる。
//! 目録はアセットIDだけを保持しパスを持たないため、カタログのような配置先からのパス解決を必要としない。

use super::{チャンク目録def::チャンク目録, 実行時チャンク目録のreaderrordef::実行時チャンク目録のreadError};
use crate::asset::{try_実行時形式からチャンク目録を読む, 実行時形式のファイル};

#[repr(transparent)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct 実行時チャンク目録のファイル(実行時形式のファイル);

impl 実行時チャンク目録のファイル {
    /// 実行時アセットのパスが宣言したチャンク目録のファイルから作る。
    pub fn from宣言したファイル(ファイル: &blitz_file::絶対ファイルパス) -> Self {
        Self(実行時形式のファイル::fromファイル(ファイル))
    }

    pub fn try_読み込む(&self) -> Result<チャンク目録, 実行時チャンク目録のreadError> {
        Ok(try_実行時形式からチャンク目録を読む(&self.0.try_バイト列を読む()?)?)
    }
}
