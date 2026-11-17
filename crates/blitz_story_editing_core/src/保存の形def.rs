//! 物語帳の保存の形。移植元(GameScriptingTheory の `物語帳素データ`)の版2と同じ RON であり、欄の名前・並び・列挙の書き方(外部タグ付け)・整形まで同じにする。
//! 移植元の `editor_data/物語帳.ron` を変換せずに読み、読んだ物語帳を書くと同じバイトの並びになる。移植元の版1は読まない(版1のファイルは無い)。
//!
//! 保存できるファイルの実装がこのファイルにあり、保存の形の素データの型と変換は子のモジュールが持つ。素データはこのクレートの中に閉じ、通信に使わない。
//! 読めない理由は、RON として読めない・バージョン不一致・確認に落ちたの3つを、型付きの `物語帳のreadError` で分ける。
//! 参照: `_doc/設計/エディターのWeb配信基盤の第3段前半の実装の設計.md` の「保存の形」。

#[path = "保存の形def/ブロック内容素データdef.rs"]
mod ブロック内容素データdef;
#[path = "保存の形def/ブロック素データdef.rs"]
mod ブロック素データdef;
#[path = "保存の形def/物語帳のreaderrordef.rs"]
mod 物語帳のreaderrordef;
#[path = "保存の形def/物語帳素データdef.rs"]
mod 物語帳素データdef;
#[path = "保存の形def/登場人物素データdef.rs"]
mod 登場人物素データdef;
#[path = "保存の形def/章素データdef.rs"]
mod 章素データdef;

use blitz_editor_core::{保存できるファイル, 保存の内容};
use ブロック内容素データdef::ブロック内容素データ;
use ブロック素データdef::ブロック素データ;
use 物語帳素データdef::物語帳素データ;
use 登場人物素データdef::登場人物素データ;
use 章素データdef::章素データ;

use crate::物語帳;

pub use 物語帳のreaderrordef::物語帳のreadError;

impl 保存できるファイル for 物語帳 {
    type 保存の内容のreadError = 物語帳のreadError;

    fn to保存の内容(&self) -> 保存の内容 {
        物語帳素データ::from物語帳(self).to保存の内容()
    }

    fn try_from保存の内容(内容: &保存の内容) -> Result<Self, 物語帳のreadError> {
        Ok(物語帳素データ::try_parseバイト列(内容.バイト列())?.try_into物語帳()?)
    }
}
