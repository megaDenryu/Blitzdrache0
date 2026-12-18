//! @explain @purpose @see 曲構成の節を増やし・変え・減らし・並べ替え・差し込む5つの操作コマンドの型契約。節は曲構成内の位置で指す。
//!
//! 位置で指すのは、同じパターンを何度も並べるのが曲構成の普通の形であり、名乗りでは1つに定まらないためである。
//! 指す先のパターンは名乗りで持つ(参照: `_doc/設計/楽曲エディター.md`「判断8」)。

use serde::{Deserialize, Serialize};

use super::指し先の解決::コマンドの指し先の解決係;
use crate::resource::music::値の範囲::{曲の節の繰り返し回数の上限, 曲の節の繰り返し回数の下限};
use crate::resource::パターンID;
use crate::resource::数値の確認::check整数が範囲内であること;
use crate::resource::検証error::資源の確認Error;

/// @explain 曲の節を追加するとは、曲構成の末尾へ節を1つ足す操作コマンドのことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 曲の節を追加する {
    #[cfg_attr(feature = "typescript", ts(type = "string"))]
    pub パターンの名乗り: パターンID,
    pub 繰り返し回数: u32,
}

/// @explain 曲の節を変えるとは、名指した位置の節が指すパターンと繰り返し回数を差し替える操作コマンドのことである。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 曲の節を変える {
    pub 節の位置: u32,
    #[cfg_attr(feature = "typescript", ts(type = "string"))]
    pub 新しいパターンの名乗り: パターンID,
    pub 新しい繰り返し回数: u32,
}

/// @explain @contract 曲の節を削除するとは、名指した位置の節を取り除く操作コマンドのことである。
/// 取り除いた位置より後ろの節は、節の位置が1つずつ前へ詰まる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 曲の節を削除する {
    pub 節の位置: u32,
}

/// @explain @purpose 曲の節を並べ替えるとは、元の位置に居る節を抜いて先の位置へ差し込む操作コマンドのことである。
/// 削除と追加の2つでも同じ曲構成は作れるが、並べ替えという1つの意思を2つへ割ると取り消しも2回になり、
/// 途中に節が1つ足りない曲構成が現れる。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 曲の節を並べ替える {
    pub 元の位置: u32,
    pub 先の位置: u32,
}

/// @explain @contract @see 曲の節を挿入するとは、名指した位置の手前へ節を1つ差し込む操作コマンドのことである。
/// 節の位置が曲構成の長さと等しいなら、末尾へ足すのと同じ意味になる(判断11の続き、issue #72)。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 曲の節を挿入する {
    pub 節の位置: u32,
    #[cfg_attr(feature = "typescript", ts(type = "string"))]
    pub パターンの名乗り: パターンID,
    pub 繰り返し回数: u32,
}

impl 曲の節を追加する {
    pub(super) fn check(&self, 解決係: &コマンドの指し先の解決係<'_>) -> Result<(), 資源の確認Error> {
        解決係.try_findパターン(&self.パターンの名乗り)?;
        check繰り返し回数("楽曲編集コマンド.繰り返し回数", self.繰り返し回数)
    }
}

impl 曲の節を挿入する {
    pub(super) fn check(&self, 解決係: &コマンドの指し先の解決係<'_>) -> Result<(), 資源の確認Error> {
        解決係.check節の挿入位置が曲構成の範囲内であること(self.節の位置)?;
        解決係.try_findパターン(&self.パターンの名乗り)?;
        check繰り返し回数("楽曲編集コマンド.繰り返し回数", self.繰り返し回数)
    }
}

impl 曲の節を変える {
    pub(super) fn check(&self, 解決係: &コマンドの指し先の解決係<'_>) -> Result<(), 資源の確認Error> {
        解決係.check節の位置が曲構成の内側であること(self.節の位置)?;
        解決係.try_findパターン(&self.新しいパターンの名乗り)?;
        check繰り返し回数("楽曲編集コマンド.新しい繰り返し回数", self.新しい繰り返し回数)
    }
}

impl 曲の節を削除する {
    pub(super) fn check(&self, 解決係: &コマンドの指し先の解決係<'_>) -> Result<(), 資源の確認Error> {
        解決係.check節の位置が曲構成の内側であること(self.節の位置)
    }
}

impl 曲の節を並べ替える {
    /// @contract 元と先が同じ位置でも拒まない。順番が変わらないだけであり、成り立たない指し先ではない。
    pub(super) fn check(&self, 解決係: &コマンドの指し先の解決係<'_>) -> Result<(), 資源の確認Error> {
        解決係.check節の位置が曲構成の内側であること(self.元の位置)?;
        解決係.check節の位置が曲構成の内側であること(self.先の位置)
    }
}

/// @purpose @see 依存も副作用も持たない純粋な検査のため自由関数として置く(CLAUDE.md「自由関数の許容2条件」(a))。
fn check繰り返し回数(フィールド名: &'static str, 繰り返し回数: u32) -> Result<(), 資源の確認Error> {
    check整数が範囲内であること(フィールド名, i64::from(繰り返し回数), i64::from(曲の節の繰り返し回数の下限), i64::from(曲の節の繰り返し回数の上限))
}
