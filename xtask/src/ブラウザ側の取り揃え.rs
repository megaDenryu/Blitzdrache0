//! @explain @see `cargo xtask browser-supply` の入口。コード健康診断の段「ブラウザ側の取り揃え」として、`editor_browser` のビルドとコード健康診断が要る材料を、揃っていなければ揃える。
//!
//! 揃えるのは2つである。サブモジュール SengenUI(`git submodule update --init`。済んでいれば何もしない)と、npm の依存(導入の記録が `package-lock.json` より古いか無ければ `npm ci`)。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第2段の実装の設計.md`「検証の手順」。

#[path = "ブラウザ側の取り揃え/ブラウザ側def.rs"]
pub(crate) mod ブラウザ側def;

use std::process::ExitCode;

use crate::リポジトリのパス::{リポジトリのルート, リポジトリの中の木を組み立てる};
use ブラウザ側def::ブラウザ側;

pub(crate) fn ブラウザ側を取り揃える() -> ExitCode {
    match ブラウザ側::from宣言したパッケージ(リポジトリのルート(), リポジトリの中の木を組み立てる().ブラウザのパッケージ().clone()).try_取り揃える() {
        Ok(()) => {
            println!("[xtask] browser-supply: 成功(サブモジュールと npm の依存が揃っている)");
            ExitCode::SUCCESS
        }
        Err(失敗) => {
            eprintln!("[xtask] browser-supply: {失敗}");
            ExitCode::FAILURE
        }
    }
}
