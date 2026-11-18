//! 保存の形のバージョンの JSON のクレート(層3の上。層5の核と層6が使う)。
//!
//! JSON の形式で、リリースバージョンと開発バージョンの組を最上位のどのキーでどう読み書きするかを、このクレートの1か所だけにまとめる。
//! キー `リリースバージョン` は、無ければ0として読む。キー `開発バージョン` は、前の書き方のファイルのキー `版` でも読む。
//! 読むときは、バージョンだけを先に読み、読み書きするバージョンと違えば本体を読まずにエラーを返す。書くときは、バージョンと本体を同じ最上位の JSON に並べる。
//! バージョンの型と判定(`保存の形のバージョン`・`check読み込み可能`・確認のエラー)は層3の `blitz_editor_core` が持ち、このクレートは JSON の書き方だけを足す。
//! 物語帳は RON で書き、キー `版` が正であるため、このクレートを使わない。
//! 参照: `.claude/規約/保存の形の版.md`、`_doc/設計/ファイル形式の版の設計.md` の「組の書き方」。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "jsonの書き方def.rs"]
mod jsonの書き方def;
#[path = "parse値.rs"]
mod parse値;
#[path = "parse内容.rs"]
mod parse内容;
#[path = "to内容.rs"]
mod to内容;
#[path = "バージョンつきで書く形def.rs"]
mod バージョンつきで書く形def;
#[path = "バージョンの欄def.rs"]
mod バージョンの欄def;

pub use jsonの書き方def::JSONの書き方;
pub use parse値::try_parse値;
pub use parse内容::try_parse内容;
pub use to内容::try_to内容;
