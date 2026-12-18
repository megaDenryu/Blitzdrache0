//! @explain @contract @see ゲームのクレート `blitz_game_rules` をゲームのDLL(Rust の dylib)として組むクレート。
//!
//! 開発中のビルドだけに入り、エンジンはエンジンの共有DLL(`blitz_engine_shared`)から使う。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節。
#![deny(unsafe_code)]

use blitz_engine_shared as _;
use blitz_engine_shared::blitz_world_execution::ホストが使う名前::{ゲームのDLLの入口, ゲームのDLLの入口の関数};

#[path = "再生の入口def.rs"]
mod 再生の入口def;

/// @explain 読み込み器が公開名で探す、初期化処理を持たないRustの入口。
#[allow(unsafe_code)]
// @safety 安全性: この公開名は本クレートのこの関数だけが定義する。同じビルドの読み込み器が共有の関数型で呼び、入口と世界実行を捨てるまでDLLを保持する。
#[unsafe(no_mangle)]
pub fn blitz_game_dll_entry() -> Box<dyn ゲームのDLLの入口> {
    Box::new(再生の入口def::再生の入口)
}

const _: ゲームのDLLの入口の関数 = blitz_game_dll_entry;
