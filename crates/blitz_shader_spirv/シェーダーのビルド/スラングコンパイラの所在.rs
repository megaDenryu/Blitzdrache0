//! slangcの所在を所有する。VULKAN_SDK配下を優先し、無ければPATH経由を試す。
//!
//! VULKAN_SDK の中の配置先は開発キットの配置が決める名前であり、パスの木で宣言する。PATH 経由はパスでなくコマンドの名前であり、探すのは OS である。

use super::シェーダービルドエラー::シェーダーのビルドError;
use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};
use std::process::Command;

/// PATH から探させるときのコマンドの名前。
const パス経由のコマンドの名前: &str = "slangc";

blitz_file::パスの木! {
    /// Vulkan の開発キット(`VULKAN_SDK`)の中で、シェーダーのビルドが使うもの。
    開発キットのパス {
        /// 開発キットの実行ファイルディレクトリ。
        実行ファイルディレクトリ: ディレクトリ(開発キットの実行ファイルディレクトリのパス) = "Bin" {
            /// slangc の実行ファイル。
            スラングコンパイラ: ファイル = "slangc.exe",
        },
    }
}

pub(crate) enum スラングコンパイラの所在 {
    開発キットの中(絶対ファイルパス),
    PATH環境変数経由,
}

impl スラングコンパイラの所在 {
    pub(crate) fn try_find実行ファイル() -> Result<Self, シェーダーのビルドError> {
        if let Ok(開発キット) = 絶対ディレクトリパス::try_from環境変数("VULKAN_SDK") {
            let 候補 = 開発キットのパス::ルートから組み立てる(開発キット).実行ファイルディレクトリ().スラングコンパイラ().clone();
            if 候補.在るか() {
                return Ok(Self::開発キットの中(候補));
            }
        }
        let パス経由 = Self::PATH環境変数経由;
        if パス経由.toコマンド().arg("-v").output().map(|出力| 出力.status.success()).unwrap_or(false) {
            return Ok(パス経由);
        }
        Err(シェーダーのビルドError::コンパイラが見つからない)
    }

    pub(super) fn toコマンド(&self) -> Command {
        match self {
            Self::開発キットの中(実行ファイル) => Command::new(実行ファイル.外部の道具へ渡すパス()),
            Self::PATH環境変数経由 => Command::new(パス経由のコマンドの名前),
        }
    }
}
