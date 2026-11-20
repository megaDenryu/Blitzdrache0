//! uvの投影: メッシュの面の角へ初めの UV を付ける投影。今は箱の6方向への投影だけである。
//! 投影は、UV の層の今の入力の全部の面の角を投影し直す。選んだ範囲だけの投影と、継ぎ目で切った再展開は作らない(作戦の決め3)。
//! 参照: `_doc/設計/モデル編集の道具のUVの展開/境目の契約の設計.md` の判断7。

#[path = "uvの投影/島の並べ方def.rs"]
mod 島の並べ方def;
#[path = "uvの投影/島を置くマスdef.rs"]
mod 島を置くマスdef;
#[path = "uvの投影/投影した島def.rs"]
mod 投影した島def;
#[path = "uvの投影/投影した点def.rs"]
mod 投影した点def;
#[path = "uvの投影/投影の方向def.rs"]
mod 投影の方向def;
#[path = "uvの投影/箱の6方向への投影.rs"]
mod 箱の6方向への投影;
#[path = "uvの投影/面のつながりdef.rs"]
mod 面のつながりdef;

use 島の並べ方def::島の並べ方;
use 島を置くマスdef::島を置くマス;
use 投影した島def::投影した島;
use 投影した点def::投影した点;
use 投影の方向def::投影の方向;

pub(crate) use 箱の6方向への投影::calc6方向へ投影したuvlist;
pub(crate) use 面のつながりdef::面のつながり;
