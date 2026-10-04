//! 入力の配置と、Cargoへ登録する変更監視を所有する。

use std::{env, path::PathBuf};

use super::{シェーダーのソースファイル名::シェーダーのソースファイル名, シェーダーの入力ファイル::シェーダーの入力ファイル, シェーダービルドエラー::シェーダービルドエラー};

pub(crate) struct シェーダーの置き場(PathBuf);

impl シェーダーの置き場 {
    pub(crate) fn 環境変数から生成する() -> Result<Self, シェーダービルドエラー> {
        let パッケージの置き場 = env::var("CARGO_MANIFEST_DIR").map_err(シェーダービルドエラー::シェーダーの置き場を取得できない)?;
        Ok(Self(PathBuf::from(パッケージの置き場).join("../../shaders")))
    }

    pub(super) fn 入力ファイルを導く(&self, 名前: シェーダーのソースファイル名) -> シェーダーの入力ファイル {
        シェーダーの入力ファイル::生成する(self.0.join(名前.ファイル名を文字列で取り出す()))
    }

    // Cargoはディレクトリ自体の変更でファイルの追加・削除も検知する。
    pub(crate) fn 変更を検知するファイルをビルドへ登録する(&self) -> Result<(), シェーダービルドエラー> {
        println!("cargo:rerun-if-changed={}", self.0.display());
        let 読み取り結果 = std::fs::read_dir(&self.0).map_err(シェーダービルドエラー::シェーダーの置き場を読めない)?;
        for エントリ結果 in 読み取り結果 {
            let エントリ = エントリ結果.map_err(シェーダービルドエラー::シェーダーの置き場を読めない)?;
            let パス = エントリ.path();
            if パス.extension().and_then(|拡張子| 拡張子.to_str()) == Some("slang") {
                println!("cargo:rerun-if-changed={}", パス.display());
            }
        }
        Ok(())
    }
}
