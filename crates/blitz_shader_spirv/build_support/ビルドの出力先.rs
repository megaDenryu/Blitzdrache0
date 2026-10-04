//! OUT_DIRの配置を所有し、コンパイル結果と静的値の宣言の置き場を導く。

use std::{env, path::PathBuf};

use super::{コンパイル結果のファイル名::コンパイル結果のファイル名, シェーダーの出力ファイル::シェーダーの出力ファイル, シェーダービルドエラー::シェーダービルドエラー};

#[derive(Clone)]
pub(crate) struct ビルドの出力先(PathBuf);

impl ビルドの出力先 {
    pub(crate) fn 環境変数から生成する() -> Result<Self, シェーダービルドエラー> {
        let 出力先 = env::var("OUT_DIR").map_err(シェーダービルドエラー::出力先を取得できない)?;
        Ok(Self(PathBuf::from(出力先)))
    }

    pub(super) fn 出力ファイルを導く(&self, 名前: コンパイル結果のファイル名) -> シェーダーの出力ファイル {
        シェーダーの出力ファイル::生成する(self.0.join(名前.パスの成分()))
    }

    pub(super) fn 静的値の宣言を書き込む(&self, モジュール名: &str, 宣言: String) -> Result<(), シェーダービルドエラー> {
        std::fs::write(self.0.join(format!("{モジュール名}の静的値.rs")), 宣言).map_err(シェーダービルドエラー::静的値の宣言を書けない)
    }
}
