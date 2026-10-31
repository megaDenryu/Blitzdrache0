//! 本番のビルドの構築: 本番のビルドを組む工程。依存の解決の検査・rustc の指定を渡す環境変数を外すこと・cargo build・組んだ実行ファイルの取り込みの検査を、この順に1つの操作で行う。
//!
//! 担当する工程は、本番のビルドを組んで、開発中のビルドだけが使うものが入っていないことを確かめることである。受け取るのは配るために足す rustc の指定で、返すのは検査を通した実行ファイルの場所か、本番のビルドの構築Error である。
//! 実行ファイルの場所は、cargo の知らせ(`compiler-artifact`)から選ぶ。組む前に場所を決めると、cargo の設定で出力先が変わったとき、前の回に組んだ別の実行ファイルを読んで合格しうる。
//! 手順をこの操作の中に閉じるのは、呼び出し側が順序を手で書くと、1つ抜けたときに漏れの検査が黙って抜けるためである。呼び出し元は、中身を知らずにこの操作を呼ぶ。
//! 外すのは、`RUSTFLAGS`・`CARGO_ENCODED_RUSTFLAGS`・`CARGO_BUILD_RUSTFLAGS` と、`CARGO_TARGET_<ターゲットの三つ組>_RUSTFLAGS` の形の環境変数である。
//! 開発中のビルドが使う `-C prefer-dynamic` が、人の環境に残った指定から本番のビルドへ入って、標準ライブラリがDLLになるのを防ぐためである。
//! 本番のビルドが自分で渡す指定(インストーラーの `CARGO_ENCODED_RUSTFLAGS`)は、外した後に足す。環境変数の名前は Windows では大文字と小文字を区別しないため、大文字に直して比べる。

use std::ffi::OsStr;
use std::process::Command;

use blitz_file::絶対ファイルパス;

use super::本番のビルドdef::本番のビルド;
use super::本番のビルドの起動def::本番のビルドの起動;
use super::本番のビルドの構築errordef::本番のビルドの構築Error;
use crate::インストーラーの組み立て::リリースのビルドの指定def::リリースのビルドの指定;
use crate::試遊のビルド::Cargoの出力;

/// 名前が決まっている、rustc の指定を渡す環境変数。
const 名前が決まっている環境変数: [&str; 3] = ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS"];
/// ターゲットごとの環境変数 `CARGO_TARGET_<三つ組>_RUSTFLAGS` の、三つ組の前と後ろ。
const ターゲットごとの環境変数の前: &str = "CARGO_TARGET_";
const ターゲットごとの環境変数の後ろ: &str = "_RUSTFLAGS";

impl 本番のビルド {
    /// 依存の解決を確かめ、rustc の指定の環境変数を外した cargo で release のビルドを走らせ、cargo の知らせが名指した実行ファイルの取り込みを確かめて、その場所を返す。
    /// 配る指定は、環境変数を外した後に足す。知らせに組むパッケージの実行ファイルが無ければ、取り込みの表の検査へ進まず「組んだ実行ファイルが無い」で返す。
    pub(crate) fn try_リリースで構築する(self, 配る指定: Option<&リリースのビルドの指定>) -> Result<絶対ファイルパス, 本番のビルドの構築Error> {
        self.check依存の解決に禁じるクレートが無いこと().map_err(本番のビルドの構築Error::本番の漏れを検出した)?;
        let 出力 = 本番のビルドの起動::new(self, 配る指定).try_組む()?;
        let 実行ファイル = self.try_知らせから実行ファイルを選ぶ(&出力)?;
        self.check組んだ実行ファイルに禁じるdllが無いこと(&実行ファイル).map_err(本番のビルドの構築Error::本番の漏れを検出した)?;
        Ok(実行ファイル)
    }

    /// 成果物の知らせのうち、組むパッケージの名前の実行ファイルを持つものから、実行ファイルの場所を選ぶ。ライブラリや他のパッケージの知らせは、実行ファイルを持たないか名前が違う。
    fn try_知らせから実行ファイルを選ぶ(self, 出力: &Cargoの出力) -> Result<絶対ファイルパス, 本番のビルドの構築Error> {
        let 組むパッケージ = self.パッケージ名();
        let 名前 = 組むパッケージ.to_string();
        let 成果物list = 出力.try_to成果物list().map_err(|理由| 本番のビルドの構築Error::ビルドの知らせを読めなかった { ビルド: self, 理由 })?;
        let 実行ファイル = 成果物list.iter().filter(|成果物| 成果物.クレート名() == 名前).find_map(|成果物| 成果物.実行ファイル()).cloned();
        実行ファイル.ok_or(本番のビルドの構築Error::組んだ実行ファイルが無い { ビルド: self, 組むパッケージ })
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
