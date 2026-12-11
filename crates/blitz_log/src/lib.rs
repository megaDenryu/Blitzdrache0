//! 起動ごとの同期ログ。保存先と容量と寿命と、時刻の書式(地域の時刻と協定世界時の時刻)を持ち、登録は実行ファイルのコンポジションルートへ委ねる。
#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "プロセス番号def.rs"]
mod プロセス番号def;
#[path = "ログの出力元def.rs"]
mod ログの出力元def;
#[path = "ログの書き込み結果def.rs"]
mod ログの書き込み結果def;
#[path = "ログを出した場所def.rs"]
mod ログを出した場所def;
#[path = "通知するログの件数def.rs"]
mod 通知するログの件数def;

#[path = "ログの1件def.rs"]
mod ログの1件def;
#[path = "ログのwrite_error.rs"]
mod ログのwrite_error;
#[path = "ログのパスの宣言.rs"]
mod ログのパスの宣言;
#[path = "ログの保存先def.rs"]
mod ログの保存先def;
#[path = "ログの出力状態def.rs"]
mod ログの出力状態def;
#[path = "ログの書き手def.rs"]
mod ログの書き手def;
#[path = "ログの起動kind.rs"]
mod ログの起動kind;
#[path = "ログの重要度def.rs"]
mod ログの重要度def;
#[path = "協定世界時からの時差def.rs"]
mod 協定世界時からの時差def;
#[path = "協定世界時の時刻def.rs"]
mod 協定世界時の時刻def;
#[path = "地域の時刻def.rs"]
mod 地域の時刻def;
#[path = "古いログの削除.rs"]
mod 古いログの削除;
#[path = "書けなかったログの件数def.rs"]
mod 書けなかったログの件数def;
#[path = "暦の日時def.rs"]
mod 暦の日時def;
#[path = "起動ごとのログのパスdef.rs"]
mod 起動ごとのログのパスdef;
#[path = "起動ごとのログのファイルdef.rs"]
mod 起動ごとのログのファイルdef;
#[path = "起動ごとのログ名def.rs"]
mod 起動ごとのログ名def;
#[path = "開発用の起動のログ名の先頭def.rs"]
mod 開発用の起動のログ名の先頭def;

pub use プロセス番号def::プロセス番号;
pub use ログの1件def::ログの1件;
pub use ログのwrite_error::ログのwriteError;
pub use ログのパスの宣言::{エディターのログのディレクトリのパス, エディターのログのパス, ログのディレクトリのパス};
pub use ログの出力元def::ログの出力元;
pub use ログの書き手def::ログの書き手;
pub use ログの起動kind::ログの起動Kind;
pub use ログの重要度def::ログの重要度;
pub use ログを出した場所def::ログを出した場所;
pub use 協定世界時からの時差def::協定世界時からの時差;
pub use 協定世界時の時刻def::協定世界時の時刻;
pub use 地域の時刻def::地域の時刻;
pub use 起動ごとのログ名def::起動ごとのログ名;
pub use 開発用の起動のログ名の先頭def::開発用の起動のログ名の先頭;
