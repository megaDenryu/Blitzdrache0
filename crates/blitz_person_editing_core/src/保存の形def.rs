//! 人物定義の保存の形。リリースバージョンと開発バージョンの組(枠と、定義した区切りごと)と、区切りを並べた JSON であり、拡張子は `blitzperson` である。
//!
//! 保存できるファイルの実装がこのファイルにあり、保存の形の素データの型と変換は子のモジュールが持つ。素データはこのクレートの中に閉じ、通信に使わない。
//! 定義していない区切りは読み飛ばし、名前を `読んだ人物定義` に残す。書くときは、定義していない区切りを書かない。保存し直すかは、書き戻す道具を作るときに決める。
//! 参照: `_doc/設計/人物定義の形式とベイクの実装の設計.md` の判断A1・A2・A3。

#[path = "保存の形def/rpgの会話素データdef.rs"]
mod rpgの会話素データdef;
#[path = "保存の形def/つながりの相手素データdef.rs"]
mod つながりの相手素データdef;
#[path = "保存の形def/つながり素データdef.rs"]
mod つながり素データdef;
#[path = "保存の形def/動機素データdef.rs"]
mod 動機素データdef;
#[path = "保存の形def/プロフィール素データdef.rs"]
mod プロフィール素データdef;
#[path = "保存の形def/人物定義のread_error.rs"]
mod 人物定義のread_error;
#[path = "保存の形def/人物定義の書く形def.rs"]
mod 人物定義の書く形def;
#[path = "保存の形def/人物定義素データdef.rs"]
mod 人物定義素データdef;
#[path = "保存の形def/区切りの素データdef.rs"]
mod 区切りの素データdef;
#[path = "保存の形def/場面の条件素データdef.rs"]
mod 場面の条件素データdef;
#[path = "保存の形def/場面素データdef.rs"]
mod 場面素データdef;
#[path = "保存の形def/定義した区切りdef.rs"]
mod 定義した区切りdef;
#[path = "保存の形def/最上位の区切りlist.rs"]
mod 最上位の区切りlist;
#[path = "保存の形def/章の範囲素データdef.rs"]
mod 章の範囲素データdef;
#[path = "保存の形def/組つきで書く区切りdef.rs"]
mod 組つきで書く区切りdef;
#[path = "保存の形def/見出し素データdef.rs"]
mod 見出し素データdef;
#[path = "保存の形def/変える手素データdef.rs"]
mod 変える手素データdef;
#[path = "保存の形def/読んだ人物定義def.rs"]
mod 読んだ人物定義def;

use blitz_editor_core::{保存できるファイル, 保存の内容};
use rpgの会話素データdef::RPGの会話素データ;
use つながりの相手素データdef::つながりの相手素データ;
use つながり素データdef::つながり素データ;
use プロフィール素データdef::プロフィール素データ;
use 動機素データdef::動機素データ;
use 変える手素データdef::変える手素データ;
use 人物定義の書く形def::人物定義の書く形;
use 人物定義素データdef::人物定義素データ;
use 区切りの素データdef::区切りの素データ;
use 場面の条件素データdef::場面の条件素データ;
use 場面素データdef::場面素データ;
use 最上位の区切りlist::最上位の区切りList;
use 章の範囲素データdef::章の範囲素データ;
use 組つきで書く区切りdef::組つきで書く区切り;
use 見出し素データdef::見出し素データ;

use crate::人物定義;

pub use 人物定義のread_error::人物定義のreadError;
pub use 定義した区切りdef::定義した区切り;
pub use 読んだ人物定義def::読んだ人物定義;

impl 保存できるファイル for 人物定義 {
    type 保存の内容のreadError = 人物定義のreadError;
    type 使い回す符号化結果 = ();

    fn to保存の内容(&self) -> 保存の内容 {
        人物定義素データ::from人物定義(self).to保存の内容()
    }

    // 読み飛ばした区切りの名前は捨てる。名前を知りたいときは `読んだ人物定義::try_parseバイト列` を使う。
    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, 人物定義のreadError> {
        Ok(読んだ人物定義::try_parseバイト列(内容.バイト列())?.into定義())
    }
}
