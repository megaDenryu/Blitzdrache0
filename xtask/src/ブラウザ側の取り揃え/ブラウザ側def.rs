//! @explain @coupled ブラウザ側: `editor_browser` の npm パッケージの、ビルドと検証が要る材料(サブモジュール SengenUI と npm の依存)を揃える係と、npm のスクリプトを走らせる命令を作る係と、揃えてビルドする係。
//! ビルドする開発用のコマンド(`editor-browser`)とインストーラーの組み立ては、同じ「揃えてビルドする」を使う。

#[path = "ブラウザ側def/ブラウザ側のビルドerror.rs"]
mod ブラウザ側のビルドerror;
#[path = "ブラウザ側def/ブラウザ側のビルド結果def.rs"]
mod ブラウザ側のビルド結果def;

use std::fmt;
use std::process::Command;

use blitz_file::絶対ディレクトリパス;

use crate::リポジトリのパス::ブラウザのパッケージのパス;
pub(crate) use ブラウザ側のビルドerror::ブラウザ側のビルドError;
pub(crate) use ブラウザ側のビルド結果def::ブラウザ側のビルド結果;

// @explain ビルド結果を書く npm のスクリプトの名前。
const ビルドのスクリプト: &str = "build";

/// @explain ブラウザ側とは、`editor_browser` の npm パッケージを、リポジトリのルートと一緒に持つ値のことである。
pub(crate) struct ブラウザ側 {
    リポジトリのルート: 絶対ディレクトリパス,
    パッケージ: ブラウザのパッケージのパス,
}

impl ブラウザ側 {
    pub(crate) fn from宣言したパッケージ(リポジトリのルート: 絶対ディレクトリパス, パッケージ: ブラウザのパッケージのパス) -> Self {
        Self { リポジトリのルート, パッケージ }
    }

    /// @explain サブモジュールと依存を、揃っていなければ揃える。揃っていれば何もしない。
    pub(crate) fn try_取り揃える(&self) -> Result<(), ブラウザ側の取り揃えError> {
        self.サブモジュールを初期化する()?;
        if self.依存の導入が古いか() {
            println!("[xtask] browser-supply: npm の依存が無いか package-lock.json より古い。npm ci を走らせる");
            self.依存を導入し直す()?;
        }
        Ok(())
    }

    /// @explain @purpose 材料を揃え、ブラウザ側の型を書き直してから `npm run build` でビルドし、ビルド結果を返す。標準出力と標準エラー出力はそのまま画面へ流す。
    /// 型を書き直すのは、`editor_browser/src/生成/` の下のファイルがコミットしない生成物であり、ビルドの前に最新の Rust の型から作るためである。
    pub(crate) fn try_取り揃えてビルドする(&self) -> Result<ブラウザ側のビルド結果, ブラウザ側のビルドError> {
        self.try_取り揃える().map_err(ブラウザ側のビルドError::取り揃えられなかった)?;
        crate::契約の書き出し::try_writeブラウザ側の型().map_err(ブラウザ側のビルドError::型を書き出せなかった)?;
        let 終了状態 = self.スクリプトの命令を作る(ビルドのスクリプト).status().map_err(ブラウザ側のビルドError::起動できなかった)?;
        if !終了状態.success() {
            return Err(ブラウザ側のビルドError::失敗した(終了状態));
        }
        ブラウザ側のビルド結果::try_new(self.パッケージ.ビルド結果().このディレクトリ().clone())
    }

    /// @explain `editor_browser` で `npm run <スクリプト>` を走らせる命令。標準出力と標準エラー出力は呼ぶ側が受ける。
    pub(crate) fn スクリプトの命令を作る(&self, スクリプト: &str) -> Command {
        self.npmの命令を作る(&["run", スクリプト])
    }

    fn サブモジュールを初期化する(&self) -> Result<(), ブラウザ側の取り揃えError> {
        let 終了状態 = Command::new("git")
            .args(["submodule", "update", "--init", "--"])
            .arg(self.パッケージ.サブモジュールフォルダー().sengen_ui().このディレクトリ().外部の道具へ渡すパス())
            .current_dir(self.リポジトリのルート.外部の道具へ渡すパス())
            .status()
            .map_err(ブラウザ側の取り揃えError::起動できなかった)?;
        終了状態.success().then_some(()).ok_or(ブラウザ側の取り揃えError::失敗した {
            命令: "git submodule update --init", 終了状態
        })
    }

    /// @explain @external 導入した版の記録が無いか、依存の固定より古ければ、導入し直す。npm は導入のたびに記録を書き直す。
    fn 依存の導入が古いか(&self) -> bool {
        let 記録 = self.パッケージ.依存の導入先().導入済みの記録().try_大きさと最終更新時刻を読む();
        let 固定 = self.パッケージ.依存の固定().try_大きさと最終更新時刻を読む();
        match (記録, 固定) {
            (Ok(記録), Ok(固定)) => 記録.最終更新時刻() < 固定.最終更新時刻(),
            _ => true,
        }
    }

    fn 依存を導入し直す(&self) -> Result<(), ブラウザ側の取り揃えError> {
        let 終了状態 = self.npmの命令を作る(&["ci"]).status().map_err(ブラウザ側の取り揃えError::起動できなかった)?;
        終了状態.success().then_some(()).ok_or(ブラウザ側の取り揃えError::失敗した { 命令: "npm ci", 終了状態 })
    }

    fn npmの命令を作る(&self, 引数: &[&str]) -> Command {
        let mut 命令 = Command::new(npmのプログラム名());
        命令.args(引数).current_dir(self.パッケージ.このディレクトリ().外部の道具へ渡すパス());
        命令
    }
}

/// @explain ブラウザ側の取り揃えErrorとは、サブモジュールか npm の依存を揃えられなかった理由のことである。
#[derive(Debug)]
pub(crate) enum ブラウザ側の取り揃えError {
    起動できなかった(std::io::Error),
    失敗した { 命令: &'static str, 終了状態: std::process::ExitStatus },
}

impl fmt::Display for ブラウザ側の取り揃えError {
    fn fmt(&self, 書き先: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::起動できなかった(誤り) => write!(書き先, "命令を起動できなかった({誤り})。Node.js と npm と git が使えるか確かめる"),
            Self::失敗した { 命令, 終了状態 } => write!(書き先, "{命令} が失敗した({終了状態})"),
        }
    }
}

/// @external npm を起こすときのプログラム名。Windows の npm はバッチのファイルなので、拡張子まで書かないと `Command` が見つけられない。旧ブラウザ版の開発サーバーの起動もこれを使う。
pub(crate) fn npmのプログラム名() -> &'static str {
    if cfg!(windows) { "npm.cmd" } else { "npm" }
}
