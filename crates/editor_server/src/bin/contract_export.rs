//! @explain @coupled editor_serverの素データ型からTypeScriptの型契約を書き出す開発用コマンド。
//! 実行(リポジトリルートで): `cargo xtask contract-export`
//! 書き出す先の名前は `リポジトリの中のパス` の宣言が持つ。

#![forbid(unsafe_code)]

use blitz_file::絶対ファイルパス;
use editor_server::リポジトリルート;

fn main() -> std::io::Result<()> {
    let リポジトリルート = リポジトリルート::解決する();
    let 生成先 = リポジトリルート.生成した型契約();
    生成先.このディレクトリ().try_ディレクトリを作る()?;

    try_write契約の本文(生成先.生存確認契約(), editor_server::契約ファイルの本文を組み立てる())?;
    try_write契約の本文(生成先.編集資源契約(), editor_server::編集資源契約の本文を組み立てる())?;
    Ok(())
}

fn try_write契約の本文(出力先: &絶対ファイルパス, 本文: String) -> std::io::Result<()> {
    出力先.try_一時ファイル経由で書き込む(本文.as_bytes())?;
    println!("{出力先}");
    Ok(())
}
