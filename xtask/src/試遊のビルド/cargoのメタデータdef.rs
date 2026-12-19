//! @external @explain @rejected Cargoのメタデータ: `cargo metadata --format-version 1 --all-features` が標準出力へ出す、組むワークスペースの1つのJSON。
//!
//! JSON は `serde_json` の `Value` で受け、導出マクロは使わない(参照: README「利用ライブラリ」serde_json の採用審査)。
//! `--all-features` を付けるのは、`resolve` が有効な feature の依存しか載せないためである。ゲームのクレートの任意の依存(feature `editor` が開くもの)も、共有DLLの依存の包含の確認で数える。
//! 欲しい項目は、`try_文字列`・`try_配列`・`試遊のビルドの宣言の値` の3つの口から取り出し、読み取った値の型(`組むワークスペース`・`試遊のビルドの宣言`・`ワークスペースのパッケージList`)へ移す。この3つの口を呼んで JSON の中身を読むのは、この3つの型を作る部品である。口を1か所へ集める作り直しは、まだしていない。

use std::process::Command;

use serde_json::Value;

use super::外部の道具の呼び出しdef::外部の道具の呼び出し;
use super::外部の道具の呼び出しerror::外部の道具の呼び出しError;
use super::組むワークスペースのルートdef::組むワークスペースのルート;

pub(super) struct Cargoのメタデータ(Value);

impl Cargoのメタデータ {
    /// @explain エラーの文言に載せる、この出力を作った道具の名前。
    pub(super) const 道具の名前: &'static str = "cargo metadata";

    /// @explain @external 組むワークスペースのルートを作業フォルダーにして、`cargo metadata` を1回走らせる。子の `cargo build` と同じ作業フォルダーと環境で走らせるのは、相対の `CARGO_TARGET_DIR` を2つが同じ場所へ解くためである。
    pub(super) fn try_問い合わせる(ルート: &組むワークスペースのルート) -> Result<Self, 外部の道具の呼び出しError> {
        let mut 命令 = Command::new("cargo");
        命令
            .current_dir(ルート.ディレクトリ().外部の道具へ渡すパス())
            .args(["metadata", "--format-version", "1", "--all-features", "--manifest-path"])
            .arg(ルート.cargoの設定ファイル().外部の道具へ渡すパス());
        println!("> cargo metadata --format-version 1 --all-features --manifest-path {}", ルート.cargoの設定ファイル());
        let 標準出力 = 外部の道具の呼び出し::new(Self::道具の名前, 命令).try_read標準出力()?;
        serde_json::from_str(&標準出力).map(Self).map_err(|エラー| Self::読めない(&エラー.to_string()))
    }

    pub(super) fn 読めない(事由: &str) -> 外部の道具の呼び出しError {
        外部の道具の呼び出しError::出力を読めない {
            道具: Self::道具の名前,
            事由: 事由.to_string(),
        }
    }

    /// @explain JSON の `/` で区切った位置にある文字列を返す。無いか文字列でなければ断る。
    pub(super) fn try_文字列(&self, ポインタ: &str) -> Result<&str, 外部の道具の呼び出しError> {
        self.0.pointer(ポインタ).and_then(Value::as_str).ok_or_else(|| Self::読めない(&format!("{ポインタ} の文字列が無い")))
    }

    /// @explain JSON の `/` で区切った位置にある配列を返す。無いか配列でなければ断る。
    pub(super) fn try_配列(&self, ポインタ: &str) -> Result<&Vec<Value>, 外部の道具の呼び出しError> {
        self.0.pointer(ポインタ).and_then(Value::as_array).ok_or_else(|| Self::読めない(&format!("{ポインタ} の配列が無い")))
    }

    /// @explain ルートの `Cargo.toml` の `[workspace.metadata."試遊のビルド"]` の値。宣言が無ければ None である。
    pub(super) fn 試遊のビルドの宣言の値(&self) -> Option<&Value> {
        self.0.pointer("/metadata/試遊のビルド")
    }
}
