//! 起動ごとの同期ログ。保存先と容量と寿命を持ち、登録は実行ファイルのコンポジションルートへ委ねる。
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "ログのパスの宣言.rs"]
mod ログのパスの宣言;
#[path = "ログの保存先def.rs"]
mod ログの保存先def;
#[path = "ログの書き手def.rs"]
mod ログの書き手def;
#[path = "ログの書き込みerrordef.rs"]
mod ログの書き込みerrordef;
#[path = "ログの行.rs"]
mod ログの行;
#[path = "ログの起動kinddef.rs"]
mod ログの起動kinddef;
#[path = "ログの重さdef.rs"]
mod ログの重さdef;
#[path = "協定世界時の時刻def.rs"]
mod 協定世界時の時刻def;
#[path = "古いログの削除.rs"]
mod 古いログの削除;
#[path = "起動ごとのログファイルdef.rs"]
mod 起動ごとのログファイルdef;
#[path = "起動ごとのログ名def.rs"]
mod 起動ごとのログ名def;

pub use ログのパスの宣言::{エディターのログのディレクトリのパス, エディターのログのパス, ログのディレクトリのパス};
pub use ログの書き手def::ログの書き手;
pub use ログの書き込みerrordef::ログの書き込みError;
pub use ログの起動kinddef::ログの起動Kind;
pub use ログの重さdef::ログの重さ;
pub use 協定世界時の時刻def::協定世界時の時刻;
pub use 起動ごとのログ名def::起動ごとのログ名;
