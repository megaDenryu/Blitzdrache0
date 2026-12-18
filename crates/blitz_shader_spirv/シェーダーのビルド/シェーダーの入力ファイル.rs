//! @explain コンパイラへ渡す入力ファイルを保持する。

use std::process::Command;

use blitz_file::絶対ファイルパス;

pub(super) struct シェーダーの入力ファイル(絶対ファイルパス);

impl シェーダーの入力ファイル {
    pub(super) fn new(ファイル: 絶対ファイルパス) -> Self {
        Self(ファイル)
    }

    pub(super) fn コンパイル引数へ加える(&self, コマンド: &mut Command) {
        コマンド.arg(self.0.外部の道具へ渡すパス());
    }
}
