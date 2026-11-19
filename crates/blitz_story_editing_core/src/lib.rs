//! 物語編集の道具のコア(エディターのWeb配信基盤の層5のうち画面を持たない側)。
//!
//! 道具のコアとは、1つの道具について、編集ファイルの型・コマンドの型・取り消しの材料の型と、その計算を持つ層のことである。
//! 編集ファイルは `物語帳` であり、検証を通った登場人物の並びと章の並びと改訂番号の組である。章は識別子・表題・意図メモ・本文(ブロックの並び)を持ち、ブロックは地の文・台詞・場面区切りのどれかである。
//! 変えるときは15の選択肢を持つ `物語帳Command` を使う。保存の形は移植元(GameScriptingTheory の `story_core` と `narrative`)の RON(版2)と同じであり、移植元の `物語帳.ron` を変換せずに読み、同じバイトの並びで書く。
//!
//! 設計解釈マーカーは、所有データの型に付ける。物語帳は `MModelState`、物語帳Command は `MCommand`、章・ブロック・登場人物は `M不変Entity`(識別子が同一性を担う)、そのほかの値の型と失敗の型は `MValueObject` である。付けない型は、元の物語帳を借りる編集の途中の型(借りた参照を持つため `M不変Data` になれない)と、保存の形の素データ(保存の形の欄を写すだけの型)であり、型ごとのコメントに理由を書く。
//!
//! 注意: このクレートは Web の契約もブラウザも知らない。道具の通信の変換(`blitz_story_editing_web`)が、このクレートの型から通信の形を作る。保存の形の素データはこのクレートの中に閉じ、通信に使わない。
//! 直接の依存の向きは `xtask/src/conform/依存の白リスト/ledger.rs` の白リストが機械で強制する。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第3段前半の実装の設計.md`。

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[cfg(test)]
#[path = "テストツール.rs"]
mod テストツール;

#[path = "ブロックdef.rs"]
mod ブロックdef;
#[path = "ブロックの中身def.rs"]
mod ブロックの中身def;
#[path = "ブロック識別子def.rs"]
mod ブロック識別子def;
#[path = "保存の形def.rs"]
mod 保存の形def;
#[path = "場面区切りの新しいブロックdef.rs"]
mod 場面区切りの新しいブロックdef;
#[path = "意図メモdef.rs"]
mod 意図メモdef;
#[path = "改訂番号def.rs"]
mod 改訂番号def;
#[path = "文def.rs"]
mod 文def;
#[path = "文の中の位置def.rs"]
mod 文の中の位置def;
#[path = "新しいブロック識別子def.rs"]
mod 新しいブロック識別子def;
#[path = "本文def.rs"]
mod 本文def;
#[path = "物語帳def.rs"]
mod 物語帳def;
#[path = "物語帳のコマンドdef.rs"]
mod 物語帳のコマンドdef;
#[path = "物語帳のコマンドの確認errordef.rs"]
mod 物語帳のコマンドの確認errordef;
#[path = "物語帳の確認errordef.rs"]
mod 物語帳の確認errordef;
#[path = "物語帳の編集def.rs"]
mod 物語帳の編集def;
#[path = "登場人物def.rs"]
mod 登場人物def;
#[path = "登場人物listdef.rs"]
mod 登場人物listdef;
#[path = "登場人物名def.rs"]
mod 登場人物名def;
#[path = "登場人物識別子def.rs"]
mod 登場人物識別子def;
#[path = "章def.rs"]
mod 章def;
#[path = "章listdef.rs"]
mod 章listdef;
#[path = "章識別子def.rs"]
mod 章識別子def;
#[path = "表題def.rs"]
mod 表題def;

pub use ブロックdef::ブロック;
pub use ブロックの中身def::ブロックの中身;
pub use ブロック識別子def::{ブロック識別子, ブロック識別子の生成Error};
pub use 保存の形def::物語帳のreadError;
pub use 意図メモdef::意図メモ;
pub use 改訂番号def::改訂番号;
pub use 文def::文;
pub use 文の中の位置def::文の中の位置;
pub use 本文def::本文;
pub use 物語帳def::{物語帳, 物語帳の書き換え};
pub use 物語帳のコマンドdef::物語帳Command;
pub use 物語帳のコマンドの確認errordef::物語帳のコマンドの確認Error;
pub use 物語帳の確認errordef::物語帳の確認Error;
pub use 登場人物def::登場人物;
pub use 登場人物名def::登場人物名;
pub use 登場人物識別子def::{登場人物識別子, 登場人物識別子の生成Error};
pub use 章def::章;
pub use 章識別子def::{章識別子, 章識別子の生成Error};
pub use 表題def::表題;

pub(crate) use 場面区切りの新しいブロックdef::場面区切りの新しいブロック;
pub(crate) use 新しいブロック識別子def::新しいブロック識別子;
pub(crate) use 登場人物listdef::登場人物List;
pub(crate) use 章listdef::{章List, 章Listの書き換え};
