//! @explain @purpose @see 打ち込みの対象と、格子の中のステップの位置の検査。操作コマンドが格子のどこへ作用するかを指す。
//!
//! パターン・トラック・行の3つを1つの型へ束ねるのは、打ち込みの4つのコマンドがこの3つを必ず揃って持つためであり、
//! 指し先が成り立つかの判定を1箇所へ閉じるためである(手本: `resource/command/道路対象def.rs`の`道路対象`)。
//! パターンを名乗りで、トラックと行を位置で指す理由は`_doc/設計/楽曲エディター.md`「判断8」にある。

use serde::{Deserialize, Serialize};

use super::指し先の解決::コマンドの指し先の解決係;
use crate::resource::music::値の範囲::ステップの位置の上限;
use crate::resource::パターンID;
use crate::resource::数値の確認::check整数が範囲内であること;
use crate::resource::検証error::資源の確認Error;

/// @explain 打ち込みの対象とは、操作コマンドが作用する格子の1行を、パターンの名乗りとトラックの位置と行の位置で
/// 1本に特定する指し先のことである。位置は先頭を0とする。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct 打ち込みの対象 {
    #[cfg_attr(feature = "typescript", ts(type = "string"))]
    pub パターンの名乗り: パターンID,
    pub トラックの位置: u32,
    pub 行の位置: u32,
}

impl 打ち込みの対象 {
    /// @contract @purpose 指し先が実在することを確認し、そのパターンの小節数を返す(呼び出し元がステップの範囲検査に要るため)。
    pub(super) fn check(&self, 解決係: &コマンドの指し先の解決係<'_>) -> Result<u32, 資源の確認Error> {
        let パターン = 解決係.try_findパターン(&self.パターンの名乗り)?;
        let トラック = 解決係.try_findトラック(self.トラックの位置)?;
        let 行数 = i64::try_from(トラック.音の並び.行数()).unwrap_or(i64::MAX);
        check整数が範囲内であること("楽曲編集コマンド.行の位置", i64::from(self.行の位置), 0, 行数 - 1)?;
        Ok(パターン.小節数)
    }
}

pub(super) fn checkステップの位置が格子の内側であること(フィールド名: &'static str, ステップ: u32, 小節数: u32) -> Result<(), 資源の確認Error> {
    check整数が範囲内であること(フィールド名, i64::from(ステップ), 0, ステップの位置の上限(小節数))
}

/// @contract 始まりが終わりより後ろの範囲は、どのステップを指すのか決まらないため拒む。
pub(super) fn check範囲の向きが正しいこと(始まりのステップ: u32, 終わりのステップ: u32) -> Result<(), 資源の確認Error> {
    if 始まりのステップ <= 終わりのステップ {
        return Ok(());
    }
    Err(資源の確認Error::組み合わせが成り立たない {
        フィールド名: "楽曲編集コマンド.終わりのステップ",
        説明: format!("始まりのステップ{始まりのステップ}より前の{終わりのステップ}を終わりにできない"),
    })
}
