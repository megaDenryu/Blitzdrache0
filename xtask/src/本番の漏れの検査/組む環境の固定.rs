//! 組む環境の固定: 本番のビルドを組む cargo の起動から、rustc の指定を渡す環境変数を外す。
//!
//! 外すのは、`RUSTFLAGS`・`CARGO_ENCODED_RUSTFLAGS`・`CARGO_BUILD_RUSTFLAGS` と、`CARGO_TARGET_<ターゲットの三つ組>_RUSTFLAGS` の形の環境変数である。
//! 開発中のビルドが使う `-C prefer-dynamic` が、人の環境に残った指定から本番のビルドへ入って、標準ライブラリがDLLになるのを防ぐためである。
//! 本番のビルドが自分で渡す指定(インストーラーの `CARGO_ENCODED_RUSTFLAGS`)は、外した後に呼び出し側が足す。
//! 環境変数の名前は Windows では大文字と小文字を区別しないため、大文字に直して比べる。

use std::ffi::OsStr;
use std::process::Command;

/// 名前が決まっている、rustc の指定を渡す環境変数。
const 名前が決まっている環境変数: [&str; 3] = ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "CARGO_BUILD_RUSTFLAGS"];
/// ターゲットごとの環境変数 `CARGO_TARGET_<三つ組>_RUSTFLAGS` の、三つ組の前と後ろ。
const ターゲットごとの環境変数の前: &str = "CARGO_TARGET_";
const ターゲットごとの環境変数の後ろ: &str = "_RUSTFLAGS";

/// 子の cargo の起動から、rustc の指定を渡す環境変数を全部外す。
pub(crate) fn rustcの指定の環境変数を外す(命令: &mut Command) {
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
