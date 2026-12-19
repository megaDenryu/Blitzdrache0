//! @explain @contract 開発用のエディターの実行ファイル。起動の引数をライブラリの入口へ渡し、その終了コードで終わる。
#![forbid(unsafe_code)]

// @purpose @external 開発中のビルドで、エンジンをエンジンの共有DLLから使うために、リンクを強いる宣言である。
// 使わない依存を rustc はリンクしないため、この1行が無いと共有DLLの側に寄らない。
#[cfg(feature = "試遊")]
use blitz_engine_shared as _;

fn main() -> std::process::ExitCode {
    blitz_editor_dev::起動の引数に従って実行して終了コードを返す(std::env::args().skip(1))
}
