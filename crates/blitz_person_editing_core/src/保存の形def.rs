//! 人物定義の保存の形。リリースバージョンと開発バージョンの組(枠と、定義した区切りごと)と、区切りを並べた JSON であり、拡張子は `blitzperson` である。
//!
//! 保存の形の素データの型と変換は子のモジュールが持つ。素データはこのクレートの中に閉じ、通信に使わない。
//! 定義していない区切りは、知らない区切りとして書かれた文字のまま持ち、保存で元の位置へ書き戻す。書く形は説明書の見本と同じで、字下げは2つの空白、区切りの先頭に組を2つ、会話の行・章の範囲・時間帯・変える手は1行に書く。
//! 層3の `保存できるファイル` は人物定義のファイルが実装する。このモジュールは、人物定義のファイルが使う読み書きの部品(読んだ人物定義・書かれた区切りList)を持つ。
//! 参照: `_doc/設計/人物定義の形式とベイクの実装の設計.md` の判断A1・A2・A3、`_doc/設計/人物定義の編集の道具の実装の設計.md` の判断P1・P2。

#[path = "保存の形def/rpgの会話素データdef.rs"]
mod rpgの会話素データdef;
#[path = "保存の形def/つながりの相手素データdef.rs"]
mod つながりの相手素データdef;
#[path = "保存の形def/つながり素データdef.rs"]
mod つながり素データdef;
#[path = "保存の形def/プロフィール素データdef.rs"]
mod プロフィール素データdef;
#[path = "保存の形def/人物定義のread_error.rs"]
mod 人物定義のread_error;
#[path = "保存の形def/人物定義の書く形def.rs"]
mod 人物定義の書く形def;
#[path = "保存の形def/人物定義素データdef.rs"]
mod 人物定義素データdef;
#[path = "保存の形def/動機素データdef.rs"]
mod 動機素データdef;
#[path = "保存の形def/区切りの素データdef.rs"]
mod 区切りの素データdef;
#[path = "保存の形def/場面の条件素データdef.rs"]
mod 場面の条件素データdef;
#[path = "保存の形def/場面素データdef.rs"]
mod 場面素データdef;
#[path = "保存の形def/変える手素データdef.rs"]
mod 変える手素データdef;
#[path = "保存の形def/定義した区切りdef.rs"]
mod 定義した区切りdef;
#[path = "保存の形def/改行なしで書くdef.rs"]
mod 改行なしで書くdef;
#[path = "保存の形def/改行なしの書き方def.rs"]
mod 改行なしの書き方def;
#[path = "保存の形def/書かれた区切りdef.rs"]
mod 書かれた区切りdef;
#[path = "保存の形def/書かれた区切りlist.rs"]
mod 書かれた区切りlist;
#[path = "保存の形def/最上位の区切りlist.rs"]
mod 最上位の区切りlist;
#[path = "保存の形def/知らない区切りdef.rs"]
mod 知らない区切りdef;
#[path = "保存の形def/章の範囲素データdef.rs"]
mod 章の範囲素データdef;
#[path = "保存の形def/組つきで書く区切りdef.rs"]
mod 組つきで書く区切りdef;
#[path = "保存の形def/見出し素データdef.rs"]
mod 見出し素データdef;
#[path = "保存の形def/読んだ人物定義def.rs"]
mod 読んだ人物定義def;

use rpgの会話素データdef::RPGの会話素データ;
use つながりの相手素データdef::つながりの相手素データ;
use つながり素データdef::つながり素データ;
use プロフィール素データdef::プロフィール素データ;
use 人物定義の書く形def::人物定義の書く形;
use 人物定義素データdef::{人物定義素データ, 枠の組};
use 動機素データdef::動機素データ;
use 区切りの素データdef::区切りの素データ;
use 場面の条件素データdef::場面の条件素データ;
use 場面素データdef::場面素データ;
use 変える手素データdef::変える手素データ;
use 改行なしで書くdef::改行なしで書く;
use 改行なしの書き方def::改行なしの書き方;
use 書かれた区切りdef::書かれた区切り;
use 最上位の区切りlist::最上位の区切りList;
use 章の範囲素データdef::章の範囲素データ;
use 組つきで書く区切りdef::組つきで書く区切り;
use 見出し素データdef::見出し素データ;

pub use 人物定義のread_error::人物定義のreadError;
pub use 定義した区切りdef::定義した区切り;
pub use 知らない区切りdef::知らない区切り;
pub(crate) use 書かれた区切りlist::書かれた区切りList;
pub use 読んだ人物定義def::読んだ人物定義;

#[cfg(test)]
#[path = "保存の形def/見本の往復足場tests.rs"]
mod 見本の往復足場tests;
