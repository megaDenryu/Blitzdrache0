//! 保存の形のバージョンの JSON のクレート(層3の上。層5の核と層6が使う)。
//!
//! JSON の形式が、リリースバージョンと開発バージョンの組を、最上位のどの鍵でどう読み書きするかを、このクレートの1か所だけが持つ。
//! 鍵 `リリースバージョン` は、無ければ0として読む。鍵 `開発バージョン` は、前の書き方のファイルの鍵 `版` でも読む。
//! 読むときは、組だけを先に読み、読み書きする組と違えば本体を読まずに断る。書くときは、組と本体を同じ最上位の JSON に並べる。
//! 組の型と判定(`保存の形のバージョン`・`check読み込み可能`・確認の誤り)は層3の `blitz_editor_core` が持ち、このクレートは JSON の書き方だけを足す。
//! 物語帳は RON で書き、鍵 `版` が正であるため、このクレートを使わない。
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
#[path = "組つきで書く形def.rs"]
mod 組つきで書く形def;
#[path = "組の欄def.rs"]
mod 組の欄def;

pub use jsonの書き方def::JSONの書き方;
pub use parse値::try_parse値;
pub use parse内容::try_parse内容;
pub use to内容::try_to内容;
