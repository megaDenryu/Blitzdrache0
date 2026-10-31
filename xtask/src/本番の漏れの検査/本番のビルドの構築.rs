//! 本番のビルドの構築: 本番のビルドを組む工程。依存の解決の検査・rustc の指定を渡す環境変数を外すこと・cargo build・組んだ実行ファイルの取り込みの検査を、この順に1つの操作で行う。
//!
//! 担当する工程は、本番のビルドを組んで、開発中のビルドだけが使うものが入っていないことを確かめることである。受け取るのは組んだ実行ファイルの場所と、配るために足す rustc の指定で、返すのは成功か、本番のビルドの構築Error である。
//! 手順をこの操作の中に閉じるのは、呼び出し側が順序を手で書くと、1つ抜けたときに漏れの検査が黙って抜けるためである。呼び出し元は、中身を知らずにこの操作を呼ぶ。
//! 外すのは、`RUSTFLAGS`・`CARGO_ENCODED_RUSTFLAGS`・`CARGO_BUILD_RUSTFLAGS` と、`CARGO_TARGET_<ターゲットの三つ組>_RUSTFLAGS` の形の環境変数である。
//! 開発中のビルドが使う `-C prefer-dynamic` が、人の環境に残った指定から本番のビルドへ入って、標準ライブラリがDLLになるのを防ぐためである。
//! 本番のビルドが自分で渡す指定(インストーラーの `CARGO_ENCODED_RUSTFLAGS`)は、外した後に足す。環境変数の名前は Windows では大文字と小文字を区別しないため、大文字に直して比べる。

use std::ffi::OsStr;
use std::process::Command;

use blitz_file::絶対ファイルパス;

use super::本番のビルドdef::本番のビルド;
use super::本番のビルドの構築errordef::本番のビルドの構築Error;
use crate::インストーラーの組み立て::リリースのビルドの指定def::リリースのビルドの指定;
use crate::リポジトリのパス::リポジトリのルート;

/// 名前が決まっている、rustc の指定を渡す環境変数。
const 名前が決まっている環境変数: [&str; 3] = ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS"];
/// ターゲットごとの環境変数 `CARGO_TARGET_<三つ組>_RUSTFLAGS` の、三つ組の前と後ろ。
const ターゲットごとの環境変数の前: &str = "CARGO_TARGET_";
const ターゲットごとの環境変数の後ろ: &str = "_RUSTFLAGS";

impl 本番のビルド {
    /// 依存の解決を確かめ、rustc の指定の環境変数を外した cargo で release のビルドを走らせ、組んだ実行ファイルの取り込みを確かめる。cargo は、リポジトリのルートで起動する。
    /// 配る指定は、環境変数を外した後に足す。組んだ実行ファイルは、組む前に決めた場所に在るものを読む。無ければ、取り込みの表の検査へ進まず「組んだ実行ファイルが無い」で返す。
    pub(crate) fn try_リリースで構築する(self, 組んだ実行ファイル: &絶対ファイルパス, 配る指定: Option<&リリースのビルドの指定>) -> Result<(), 本番のビルドの構築Error> {
        self.check依存の解決に禁じるクレートが無いこと().map_err(本番のビルドの構築Error::本番の漏れを検出した)?;
        println!("> cargo {}", self.リリースのビルドの引数().join(" "));
        let ルート = リポジトリのルート();
        let mut 命令 = Command::new("cargo");
        命令.args(self.リリースのビルドの引数()).current_dir(ルート.外部の道具へ渡すパス());
        rustcの指定の環境変数を外す(&mut 命令);
        if let Some(指定) = 配る指定 {
            指定.apply環境変数(&mut 命令);
        }
        let 終了状態 = 命令.status().map_err(|エラー| 本番のビルドの構築Error::ビルドの道具cargoを起動できなかった { ビルド: self, エラー })?;
        if !終了状態.success() {
            return Err(本番のビルドの構築Error::ビルドの道具cargoが失敗して終わった {
                ビルド: self, 終了状態: 終了状態.to_string()
            });
        }
        if !組んだ実行ファイル.在るか() {
            return Err(本番のビルドの構築Error::組んだ実行ファイルが無い {
                ビルド: self,
                実行ファイル: 組んだ実行ファイル.clone(),
            });
        }
        self.check組んだ実行ファイルに禁じるdllが無いこと(組んだ実行ファイル).map_err(本番のビルドの構築Error::本番の漏れを検出した)
    }
}

/// 子の cargo の起動から、rustc の指定を渡す環境変数を全部外す。依存の解決を求める cargo tree の起動も、これを通す。
pub(super) fn rustcの指定の環境変数を外す(命令: &mut Command) {
    for (名前, _) in std::env::vars_os() {
        if rustcの指定を渡す環境変数か(&名前) {
            命令.env_remove(&名前);
        }
    }
}

fn rustcの指定を渡す環境変数か(名前: &OsStr) -> bool {
    let Some(名前) = 名前.to_str() else {
        return false;
    };
    let 大文字の名前 = 名前.to_ascii_uppercase();
    名前が決まっている環境変数.contains(&大文字の名前.as_str()) || (大文字の名前.starts_with(ターゲットごとの環境変数の前) && 大文字の名前.ends_with(ターゲットごとの環境変数の後ろ))
}
