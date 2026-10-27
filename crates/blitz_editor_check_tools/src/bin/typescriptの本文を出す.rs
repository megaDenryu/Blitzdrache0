//! 2つの確認用の道具の、道具の種類の名前と素データの TypeScript の本文を標準出力へ出す開発用の実行ファイル。生成する型の一覧はこのファイルが持つ。
//! 実行(リポジトリの根で): `cargo xtask contract-export`。xtask がこの出力を `editor_browser/src/生成/` の下のファイルへ書き、検証の手順の生成した型の照合がディスクの写しと比べる。
//!
//! 素データの型は、この本文の中で閉じる(Web の契約の型を参照しない)。確認用のメモの素データは文字列であり、宣言を要らない。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第2段の実装の設計.md`「生成した型」。

#![forbid(unsafe_code)]

use blitz_editor_check_tools::{確認用のメモの道具, 確認用の数の並びのコマンドの素データ, 確認用の数の並びの道具};
use blitz_editor_web_core::TypeScriptの本文;

fn main() {
    TypeScriptの本文::new()
        .with道具の素データ(&確認用のメモの道具)
        .with道具の素データ(&確認用の数の並びの道具)
        .with型の宣言::<確認用の数の並びのコマンドの素データ>()
        .print();
}
