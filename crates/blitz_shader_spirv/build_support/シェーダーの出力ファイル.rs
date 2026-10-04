//! コンパイラが書く出力ファイルのパスを保持する。

use std::{path::PathBuf, process::Command};

pub(super) struct シェーダーの出力ファイル(PathBuf);

impl シェーダーの出力ファイル {
    pub(super) fn 生成する(パス: PathBuf) -> Self {
        Self(パス)
    }

    pub(super) fn コンパイル引数へ加える(&self, コマンド: &mut Command) {
        コマンド.arg("-o").arg(&self.0);
    }
}
