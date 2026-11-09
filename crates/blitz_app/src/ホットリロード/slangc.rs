//! 実行時のslangc発見。`blitz_shader_spirv`のビルドスクリプトと同じ探し方だが、ビルドスクリプトと実行バイナリは
//! 別のコンパイル単位のためコードは共有できず、ここに同等のロジックを持つ。
//!
//! Vulkan SDK の中のslangcの名前はパスの木で宣言し、ルートの Vulkan SDK のディレクトリは環境変数 `VULKAN_SDK` から作る。

use std::ffi::OsStr;
use std::process::Command;

use blitz_file::{絶対ディレクトリパス, 絶対ファイルパス};

use super::シェーダーの再コンパイルerror::シェーダーの再コンパイルError;

/// Vulkan SDK のディレクトリを教える環境変数の名前。
const 開発キットを教える環境変数: &str = "VULKAN_SDK";
/// PATHから探すときのslangcのコマンド名。
const パスから探すコマンド名: &str = "slangc";

blitz_file::パスの木! {
    /// Vulkan SDK のディレクトリの中の、シェーダーのコンパイラ。
    Vulkanの開発キットのパス {
        /// 開発キットの実行ファイルディレクトリ。
        実行ファイル: ディレクトリ(開発キットの実行ファイルのパス) = "Bin" {
            /// Slang のシェーダーのコンパイラ。
            スラングのコンパイラ: ファイル = "slangc.exe",
        },
    }
}

pub(super) enum スランガー位置 {
    絶対パス(絶対ファイルパス),
    パス経由,
}

impl スランガー位置 {
    pub(super) fn プログラム名(&self) -> &OsStr {
        match self {
            Self::絶対パス(パス) => パス.外部の道具へ渡すパス().as_os_str(),
            Self::パス経由 => OsStr::new(パスから探すコマンド名),
        }
    }
}

pub(super) fn try_スランガーの実行位置を発見する() -> Result<スランガー位置, シェーダーの再コンパイルError> {
    if let Ok(開発キット) = 絶対ディレクトリパス::try_from環境変数(開発キットを教える環境変数) {
        let 候補 = Vulkanの開発キットのパス::ルートから組み立てる(開発キット).実行ファイル().スラングのコンパイラ().clone();
        if 候補.在るか() {
            return Ok(スランガー位置::絶対パス(候補));
        }
    }

    let path経由で動くか = Command::new(パスから探すコマンド名).arg("-v").output().map(|出力| 出力.status.success()).unwrap_or(false);
    if path経由で動くか {
        return Ok(スランガー位置::パス経由);
    }

    Err(シェーダーの再コンパイルError::スランガーが見つからない)
}
