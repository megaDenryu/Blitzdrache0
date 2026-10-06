//! slangcの所在を所有する。VULKAN_SDK配下を優先し、無ければPATH経由を試す。

use super::シェーダービルドエラー::シェーダービルドエラー;
use std::{env, path::PathBuf, process::Command};

pub(crate) struct スラングコンパイラの所在(PathBuf);

impl スラングコンパイラの所在 {
    pub(crate) fn 実行ファイルを探す() -> Result<Self, シェーダービルドエラー> {
        if let Ok(開発キット) = env::var("VULKAN_SDK") {
            let 候補 = PathBuf::from(開発キット).join("Bin").join("slangc.exe");
            if 候補.is_file() {
                return Ok(Self(候補));
            }
        }
        let パス経由 = Self(PathBuf::from("slangc"));
        if パス経由.コマンドを作る().arg("-v").output().map(|出力| 出力.status.success()).unwrap_or(false) {
            return Ok(パス経由);
        }
        Err(シェーダービルドエラー::コンパイラが見つからない)
    }

    pub(super) fn コマンドを作る(&self) -> Command {
        Command::new(&self.0)
    }
}
