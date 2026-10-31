//! ゲームのクレート `blitz_game_rules` をゲームのDLL(Rust の dylib)として組むクレート。
//!
//! 開発中のビルドだけに入り、エンジンはエンジンの共有DLL(`blitz_engine_shared`)から使う。ゲームのDLLの入口の関数は、別の単位が足す。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節。
#![forbid(unsafe_code)]

pub use blitz_game_rules;
use blitz_engine_shared as _;
