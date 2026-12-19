//! @explain @contract @purpose 組むワークスペースのルート: `cargo xtask playtest-build` が組むワークスペースのルートのディレクトリ。`cargo metadata` と子の cargo は、このディレクトリを作業フォルダーにして同じ環境で走る。
//!
//! `--workspace <パス>` が無ければ xtask のリポジトリ(エンジン)のルートである。相対パスは xtask を起動した作業フォルダーから絶対パスへ直す。この直しは入口の1回だけであり、流れの途中で作業フォルダーを読まない。

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use super::試遊のビルドerror::試遊のビルドError;
use crate::リポジトリのパス::{リポジトリのルート, リポジトリの中のパス};

const ワークスペースを指す引数: &str = "--workspace";

pub(super) struct 組むワークスペースのルート(絶対ディレクトリパス);

impl 組むワークスペースのルート {
    /// @explain 引数が無ければエンジン自身のワークスペースのルート、`--workspace <パス>` ならそのパスを絶対パスへ直したものを返す。ほかの引数は断る。
    pub(super) fn try_from引数(引数list: &[String]) -> Result<Self, 試遊のビルドError> {
        match 引数list {
            [] => Ok(Self(リポジトリのルート())),
            [名前, パス] if 名前.as_str() == ワークスペースを指す引数 => 絶対ディレクトリパス::try_from起動引数(パス)
                .map(Self)
                .map_err(|理由| 試遊のビルドError::組むワークスペースのパスを決められない { 指定: パス.clone(), 理由 }),
            _ => Err(試遊のビルドError::引数を読めない { 引数list: 引数list.to_vec() }),
        }
    }

    pub(super) fn ディレクトリ(&self) -> &絶対ディレクトリパス {
        &self.0
    }

    /// @explain ルートの `Cargo.toml`。宣言と、宣言の誤りの文言が指すファイルである。
    pub(super) fn cargoの設定ファイル(&self) -> 絶対ファイルパス {
        リポジトリの中のパス::ルートから組み立てる(self.0.clone()).ワークスペースの宣言().clone()
    }
}
