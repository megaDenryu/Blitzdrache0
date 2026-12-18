//! @explain @purpose @contract トラック1本の設定を差し替える3つの操作コマンドの型契約。いずれもトラックを位置で指す。
//!
//! 位置で指すのは、トラックの一覧が楽曲の構成そのものであり、今のところ追加と削除の操作を持たないためである。
//! 進行の割り当ての「無し」は、そのトラックが楽曲全体の進行に従うという意味である。

use serde::{Deserialize, Serialize};

use super::指し先の解決::コマンドの指し先の解決係;
use crate::resource::music::値の範囲::{音量と効果の比の上限, 音量と効果の比の下限};
use crate::resource::数値の確認::check小数が範囲内であること;
use crate::resource::検証error::資源の確認Error;
use crate::resource::{コード進行参照, 楽器};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct トラックの楽器を変える {
    pub トラックの位置: u32,
    pub 新しい楽器: 楽器,
}

/// @explain トラックの音量を変えるとは、名指したトラックの音量の比を差し替える操作コマンドのことである。
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct トラックの音量を変える {
    pub トラックの位置: u32,
    pub 新しい音量: f64,
}

/// @explain @contract トラックの進行の割り当てを変えるとは、名指したトラックが従うコード進行を差し替える操作コマンドのことである。
/// 「無し」はそのトラックが楽曲全体の進行に従うという意味であり、欄の書き忘れとは違う。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct トラックの進行の割り当てを変える {
    pub トラックの位置: u32,
    pub 新しい進行の割り当て: Option<コード進行参照>,
}

impl トラックの楽器を変える {
    /// @purpose @contract @see 音の並びの音の種類(音高・打楽器)と食い違う楽器を拒むのは、打楽器の行へ音高の楽器が載った楽曲
    /// (逆も同様)を作らせないためである(参照: `_doc/設計/楽曲エディター.md`「判断17」)。
    pub(super) fn check(&self, 解決係: &コマンドの指し先の解決係<'_>) -> Result<(), 資源の確認Error> {
        let トラック = 解決係.try_findトラック(self.トラックの位置)?;
        if トラック.音の並び.受け入れる楽器か(self.新しい楽器) {
            return Ok(());
        }
        Err(資源の確認Error::組み合わせが成り立たない {
            フィールド名: "楽曲編集コマンド.新しい楽器",
            説明: format!("{:?}の行を持つトラックへ{:?}の楽器は割り当てられない", トラック.音の並び.音の種類を得る(), self.新しい楽器.音の種類を得る()),
        })
    }
}

impl トラックの音量を変える {
    pub(super) fn check(&self, 解決係: &コマンドの指し先の解決係<'_>) -> Result<(), 資源の確認Error> {
        解決係.try_findトラック(self.トラックの位置)?;
        check小数が範囲内であること("楽曲編集コマンド.新しい音量", self.新しい音量, 音量と効果の比の下限, 音量と効果の比の上限)
    }
}

impl トラックの進行の割り当てを変える {
    pub(super) fn check(&self, 解決係: &コマンドの指し先の解決係<'_>) -> Result<(), 資源の確認Error> {
        解決係.try_findトラック(self.トラックの位置)?;
        match &self.新しい進行の割り当て {
            Some(参照) => 解決係.check進行の参照が解決できること(参照),
            None => Ok(()),
        }
    }
}
