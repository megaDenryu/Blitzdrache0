//! @explain @purpose @coupled 本番のビルドの起動: 本番のビルドを組む cargo の1回の起動。
//!
//! 標準出力のJSONの知らせを受けるのは、組んだ実行ファイルを cargo の知らせから選び、cargo の設定で出力先が変わっても前の回のファイルを読まないためである。
//! 知らせの形式は開発中のビルドの起動と同じ `json-render-diagnostics` であり、進み具合と診断は標準エラーに流す。
//! 配る指定は、rustc の指定を渡す環境変数を外した後に足す。cargo は、リポジトリのルートで起動する。

use std::process::{Command, Stdio};

use super::本番のビルドdef::本番のビルド;
use super::本番のビルドの構築::rustcの指定の環境変数を外す;
use super::本番のビルドの構築error::本番のビルドの構築Error;
use crate::インストーラーの組み立て::リリースのビルドの指定def::リリースのビルドの指定;
use crate::リポジトリのパス::リポジトリのルート;
use crate::試遊のビルド::{Cargoの出力, 外部の道具の呼び出しError};

const 知らせの形式の引数: [&str; 2] = ["--message-format", "json-render-diagnostics"];

pub(super) struct 本番のビルドの起動<'参照> {
    ビルド: 本番のビルド,
    配る指定: Option<&'参照 リリースのビルドの指定>,
}

impl<'参照> 本番のビルドの起動<'参照> {
    pub(super) fn new(ビルド: 本番のビルド, 配る指定: Option<&'参照 リリースのビルドの指定>) -> Self {
        Self { ビルド, 配る指定 }
    }

    /// @explain cargo に本番のビルドを1回組ませ、標準出力(1行に1つのJSON)を返す。cargo が失敗して終わったときは、知らせを読まずに断る。
    pub(super) fn try_組む(&self) -> Result<Cargoの出力, 本番のビルドの構築Error> {
        let ビルド = self.ビルド;
        let 引数list: Vec<String> = ビルド.リリースのビルドの引数().into_iter().chain(知らせの形式の引数.map(String::from)).collect();
        println!("> cargo {}", 引数list.join(" "));
        let mut 命令 = Command::new("cargo");
        命令.args(&引数list).current_dir(リポジトリのルート().外部の道具へ渡すパス()).stderr(Stdio::inherit());
        rustcの指定の環境変数を外す(&mut 命令);
        if let Some(指定) = self.配る指定 {
            指定.apply環境変数(&mut 命令);
        }
        let 出力 = 命令.output().map_err(|エラー| 本番のビルドの構築Error::ビルドの道具cargoを起動できなかった { ビルド, エラー })?;
        if !出力.status.success() {
            return Err(本番のビルドの構築Error::ビルドの道具cargoが失敗して終わった {
                ビルド, 終了状態: 出力.status.to_string()
            });
        }
        let 標準出力 = String::from_utf8(出力.stdout).map_err(|_| 本番のビルドの構築Error::ビルドの知らせを読めなかった {
            ビルド,
            理由: 外部の道具の呼び出しError::出力を読めない {
                道具: Cargoの出力::道具の名前,
                事由: String::from("標準出力がUTF-8でない"),
            },
        })?;
        Ok(Cargoの出力::from標準出力(標準出力))
    }
}
