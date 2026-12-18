//! @explain @contract @coupled @see エディターの本番の実行ファイル。起動の引数をそのまま本体の本番の入口へ渡し、返った終了コードで終わるだけである。エディター自体の開発用の起動は持たない。
//! アプリのアイコンの埋め込み(`build.rs`)は package に残り、この実行ファイルへ埋め込む。
//! 参照: `_doc/設計/エディターの開発用の実行ファイルの実装の設計.md` の1節。
#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// @purpose @external 開発中のビルドで、エンジンをエンジンの共有DLLから使うために、リンクを強いる宣言である。
// 使わない依存を rustc はリンクしないため、この1行が無いと共有DLLの側に寄らない。
#[cfg(feature = "試遊")]
use blitz_engine_shared as _;

use std::process::ExitCode;

fn main() -> ExitCode {
    blitz_editor::起動の入口::起動の引数に従って実行して終了コードを返す(std::env::args().skip(1))
}
