//! 同じ開発中のビルドのゲームの DLL を照合して読み込み、入口と世界実行の寿命を保つ読み込み器。
//!
//! 公開する世界実行はホスト側の包みであり、中身を捨てるまで DLL を保つ。包みの各メソッドは、ゲームの panic の本文を String へ写して中身を捨ててから、ゲームのpanicの本文(`ゲームのpanicの本文`)で投げ直す。
//! 実行ファイルのパスと置き場のパスは、エディターのコンポジションルートが組んで渡す。このクレートはパスを組み立てない。
//! 後始末が panic したときは DLL を外さず、以後の読み込みを断る。
//! 参照: `_doc/設計/試遊のDLLの実装の設計.md` の3.3と3.4。
#![deny(unsafe_code)]
#![warn(missing_docs)]

#[path = "dllに属する値def.rs"]
mod dllに属する値def;
#[path = "dllの世界実行def.rs"]
mod dllの世界実行def;
#[path = "dllの持ち主def.rs"]
mod dllの持ち主def;
#[allow(unsafe_code)]
#[path = "dllの操作.rs"]
mod dllの操作;
#[path = "panicの後始末.rs"]
mod panicの後始末;
#[path = "ゲームのdllの操作errordef.rs"]
mod ゲームのdllの操作errordef;
#[path = "ゲームのdllの操作kinddef.rs"]
mod ゲームのdllの操作kinddef;
#[path = "ゲームのpanicの本文def.rs"]
mod ゲームのpanicの本文def;
#[path = "ゲームのpanicの本文の入口足場.rs"]
mod ゲームのpanicの本文の入口足場;
#[path = "ビルドのファイルdef.rs"]
mod ビルドのファイルdef;
#[path = "ビルドの照合errordef.rs"]
mod ビルドの照合errordef;
#[path = "ビルドの記録の識別def.rs"]
mod ビルドの記録の識別def;
#[path = "動いているビルドの記載def.rs"]
mod 動いているビルドの記載def;
#[path = "照合済みのゲームdlldef.rs"]
mod 照合済みのゲームdlldef;
#[path = "読み込んだゲームのdlldef.rs"]
mod 読み込んだゲームのdlldef;

pub use blitz_dev_build_record::開発中のビルド置き場のパス;
pub use ゲームのdllの操作errordef::ゲームのDLLの操作Error;
pub use ゲームのdllの操作kinddef::ゲームのDLLの操作Kind;
pub use ゲームのpanicの本文def::ゲームのpanicの本文;
pub use ビルドの照合errordef::ビルドの照合Error;
pub use ビルドの記録の識別def::ビルドの記録の識別;
pub use 読み込んだゲームのdlldef::読み込んだゲームのDLL;
