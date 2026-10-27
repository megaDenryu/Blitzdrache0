//! Web ゲートウェイ。Web ゲートウェイとは、エディターの実行ファイルの中で動き、ブラウザからの HTTP と WebSocket の接続を受け、道具を知らないまま編集ファイルの操作を仲立ちするクレートのことである。
//!
//! 持つものは、待ち受け(axum と、tokio の実行時を持つ自分のスレッド)・接続の検査・入口・イベントループへ要求を届ける約束・変更の通知の配り・待ち受け範囲とポートの方式・配信の URL・手書きの最小の HTML である。
//! 要求の受け手と起動の印の実体は、イベントループを持つ層6が作る。このクレートは Web の契約(`blitz_editor_web_core`)の型で受け手と話し、HTTP へ写すだけである。
//! 起動は `動いているゲートウェイ::try_起動`、停止は `動いているゲートウェイ::止める` である。
//!
//! 入口は、HTTP の要求を Web の要求へ読み、`要求の届け先` でイベントループへ届け、返事を決まった時間だけ待って JSON で返す。変更の通知は、イベントループの側が broadcast へ送り、WebSocket の接続ごとに購読して配る。
//!
//! 注意: 日本語の経路は日本語のまま登録する。ブラウザがパーセント符号で送る経路は、ルーターが照合する前に `経路の符号を解く層` が解く。
//! 注意: 接続の検査と経路の符号を解く層は、入口を並べたルーターの外側に掛ける(`ゲートウェイの状態::into_ルーター`)。入口をどこへ足しても検査を受けるためである。
//! 参照: `_doc/設計/エディターのWeb配信基盤.md`「層と依存の向き」「判断1」「判断5」、`_doc/設計/エディターのWeb配信基盤の第1段の実装の設計.md`。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;

#[path = "webの要求の入口.rs"]
mod webの要求の入口;
#[path = "ゲートウェイの状態def.rs"]
mod ゲートウェイの状態def;
#[path = "ゲートウェイの起動errordef.rs"]
mod ゲートウェイの起動errordef;
#[path = "ポートの方式def.rs"]
mod ポートの方式def;
#[path = "ポート番号def.rs"]
mod ポート番号def;
#[path = "入口の処理errordef.rs"]
mod 入口の処理errordef;
#[path = "動いているゲートウェイdef.rs"]
mod 動いているゲートウェイdef;
#[path = "変更の通知の入口.rs"]
mod 変更の通知の入口;
#[path = "届ける要求def.rs"]
mod 届ける要求def;
#[path = "待ち受けの設定def.rs"]
mod 待ち受けの設定def;
#[path = "待ち受け範囲def.rs"]
mod 待ち受け範囲def;
#[path = "接続の検査の層.rs"]
mod 接続の検査の層;
#[path = "接続を断る理由def.rs"]
mod 接続を断る理由def;
#[path = "接続元の申告def.rs"]
mod 接続元の申告def;
#[path = "最初のページ.rs"]
mod 最初のページ;
#[path = "権限の表記def.rs"]
mod 権限の表記def;
#[path = "経路の符号を解く層.rs"]
mod 経路の符号を解く層;
#[path = "要求の届け先def.rs"]
mod 要求の届け先def;
#[path = "配信のurldef.rs"]
mod 配信のurldef;

pub use ゲートウェイの起動errordef::ゲートウェイの起動Error;
pub use ポートの方式def::ポートの方式;
pub use ポート番号def::{ポート番号, ポート番号の生成Error};
pub use 動いているゲートウェイdef::動いているゲートウェイ;
pub use 届ける要求def::{届ける要求, 要求の返事};
pub use 待ち受けの設定def::待ち受けの設定;
pub use 待ち受け範囲def::待ち受け範囲;
pub use 要求の届け先def::{要求の届け先, 要求の届け先が閉じたError};
pub use 配信のurldef::配信のURL;
