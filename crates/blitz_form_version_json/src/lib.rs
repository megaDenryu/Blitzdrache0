//! 保存の形のバージョンを付けた JSON を読み書きするクレート(層3の上。層5の核と層6が使う)。
//!
//! このクレートは、JSON の形式でリリースバージョンと開発バージョンの組を最上位のどのキーでどう読み書きするかを1か所だけにまとめる。
//! このクレートは、キー `リリースバージョン` が無ければ0として読み、キー `開発バージョン` は前の書き方のファイルのキー `版` でも読む。
//! 読むときは、バージョンだけを先に読み、読み書きするバージョンと違えば本体を読まずにエラーを返す。書くときは、バージョンと本体を JSON の最上位に並べる。
//! バージョンの型と判定(`保存の形のバージョン`・`check読み込み可能`・確認のエラー)は層3の `blitz_editor_core` が持ち、このクレートは JSON の書き方だけを足す。
//! 物語帳は RON で書き、キー `版` が正であるため、このクレートを使わない。
//! 参照: `.claude/規約/保存の形の版.md`、`_doc/設計/ファイル形式の版の設計.md` の「組の書き方」。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "jsonの書き方def.rs"]
mod jsonの書き方def;
#[path = "parse_json値.rs"]
mod parse_json値;
#[path = "parse_jsonバイト列.rs"]
mod parse_jsonバイト列;
#[path = "to_jsonバイト列.rs"]
mod to_jsonバイト列;
#[path = "バージョンつきで書く形def.rs"]
mod バージョンつきで書く形def;
#[path = "バージョンの欄def.rs"]
mod バージョンの欄def;

pub use jsonの書き方def::JSONの書き方;
pub use parse_json値::try_parse_json値;
pub use parse_jsonバイト列::try_parse_jsonバイト列;
pub use to_jsonバイト列::try_to_jsonバイト列;
