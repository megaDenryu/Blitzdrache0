//! 開発中のビルドの記録。担当するのは、記録の形・記録のファイル・材料のソースルートのファイル・ファイルの内容を識別する値の計算・実際のファイルと記録の照らし合わせである。
//!
//! 開発中のビルドでは、エディター・エンジンの共有DLL・ゲームのDLLを同じビルドで組む。違うビルドのファイルを組み合わせると型の配置が合わず、未定義の動作になる。
//! `cargo xtask playtest-build` が、出力先へ並べたファイルの内容の識別値をビルドの記録に書く。エディターの読み込み器は、ゲームのDLLを読み込む前に、動いているエディターと出力先のファイルを記録と照らし合わせる。
//! 内容の識別値の計算は版をまたいで同じ値を出し、食い違いを見つけるためのものである。改ざんへの備えではない。
//!
//! 注意: このクレートは `blitz_file` 以外に依存しない。ゲーム・エンジン・エディターのどのクレートにも依存しない。`xtask` と読み込み器の両方が依存するため、依存を増やすと `xtask` の組み直しが増える。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の2節と3.4。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "ビルドの記録def.rs"]
mod ビルドの記録def;
#[path = "ビルドの記録との一致の確認errordef.rs"]
mod ビルドの記録との一致の確認errordef;
#[path = "ビルドの記録のparseerrordef.rs"]
mod ビルドの記録のparseerrordef;
#[path = "ビルドの記録のreaderrordef.rs"]
mod ビルドの記録のreaderrordef;
#[path = "ビルドの記録のwriteerrordef.rs"]
mod ビルドの記録のwriteerrordef;
#[path = "ビルドの記録のファイルdef.rs"]
mod ビルドの記録のファイルdef;
#[path = "ビルドの記録の生成errordef.rs"]
mod ビルドの記録の生成errordef;
#[path = "ファイルの記載def.rs"]
mod ファイルの記載def;
#[path = "内容の識別値def.rs"]
mod 内容の識別値def;
#[path = "出力先のパスの宣言.rs"]
mod 出力先のパスの宣言;
#[path = "材料のソースルートのreaderrordef.rs"]
mod 材料のソースルートのreaderrordef;
#[path = "材料のソースルートのwriteerrordef.rs"]
mod 材料のソースルートのwriteerrordef;
#[path = "材料のソースルートのファイルdef.rs"]
mod 材料のソースルートのファイルdef;
#[path = "記録されるファイルの役割def.rs"]
mod 記録されるファイルの役割def;

pub use ビルドの記録def::ビルドの記録;
pub use ビルドの記録との一致の確認errordef::ビルドの記録との一致の確認Error;
pub use ビルドの記録のparseerrordef::ビルドの記録のparseError;
pub use ビルドの記録のreaderrordef::ビルドの記録のreadError;
pub use ビルドの記録のwriteerrordef::ビルドの記録のwriteError;
pub use ビルドの記録のファイルdef::ビルドの記録のファイル;
pub use ビルドの記録の生成errordef::ビルドの記録の生成Error;
pub use ファイルの記載def::ファイルの記載;
pub use 内容の識別値def::内容の識別値;
pub use 出力先のパスの宣言::開発中のビルド出力先のパス;
pub use 材料のソースルートのreaderrordef::材料のソースルートのreadError;
pub use 材料のソースルートのwriteerrordef::材料のソースルートのwriteError;
pub use 材料のソースルートのファイルdef::材料のソースルートのファイル;
pub use 記録されるファイルの役割def::記録されるファイルの役割Kind;
