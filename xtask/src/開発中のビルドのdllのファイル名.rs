//! @explain @coupled @contract 開発中のビルドのdllのファイル名: 開発中のビルドが組むDLLと、標準ライブラリのDLLのファイル名の、1か所の定数。
//!
//! 共有DLLとゲームのDLLのファイル名は、組むクレートの名前(`開発中のビルドだけのクレート名.rs`)から導く。DLLの名前の文字列はここの1か所に持つ。

use crate::開発中のビルドだけのクレート名::{ゲームのDLLのクレート名の字面, 共有DLLのクレート名の字面};

pub(crate) const 共有DLLのファイル名: &str = concat!(共有DLLのクレート名の字面!(), ".dll");
pub(crate) const ゲームのDLLのファイル名: &str = concat!(ゲームのDLLのクレート名の字面!(), ".dll");
/// @external @explain 標準ライブラリのDLLのファイル名の前置き。Rust の標準ライブラリのDLLは `std-` に版を表す文字列を続けた名前である。
pub(crate) const 標準ライブラリのDLLのファイル名の前置き: &str = "std-";
