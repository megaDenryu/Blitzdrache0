//! @explain @purpose @coupled @see トラック1本ぶんの打ち込みの格子の型契約。行がそのトラックの音の並びの1行に、列がそのパターンの
//! 小節数から決まるステップ数(小節数×小節あたりのステップ数)に対応する。
//!
//! セルの値をこの層が0から4の整数で持つのは、JSONの直列化の都合である。この数値を打点・伸ばし・
//! 制約の外の区別へ解くのはブラウザの編集モデルであり、その変換は境界1箇所に閉じる
//! (参照: `_doc/設計/楽曲エディター.md`「判断3」)。

use serde::{Deserialize, Serialize};

use super::super::数値の確認::check整数が範囲内であること;
use super::super::検証error::資源の確認Error;
use super::値の範囲::{格子のセルの値の上限, 格子のセルの値の下限};

/// @proof @contract トラックの格子とは、1つのパターンの中でトラック1本が鳴らす音を、行とステップの表で表したもののことである。
/// 行の数はそのトラックの音の並びの長さに、列の数はそのパターンの小節数から決まるステップ数に合わせる。
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
pub struct トラックの格子 {
    pub 行一覧: Vec<Vec<u8>>,
}

impl トラックの格子 {
    /// @contract 行の本数がトラックの音の並びと同じで、各行がパターンの小節数から決まるステップ数を持ち、
    /// 各セルの値が0から4に収まることを確認する。
    pub(super) fn check音の並びに沿うこと(&self, 音の並びの行数: usize, ステップ数: usize) -> Result<(), 資源の確認Error> {
        if self.行一覧.len() != 音の並びの行数 {
            return Err(資源の確認Error::件数が期待と違う {
                フィールド名: "トラックの格子.行一覧",
                期待件数: 音の並びの行数,
                実際件数: self.行一覧.len(),
            });
        }
        for 行 in &self.行一覧 {
            check行1つが格子の長さに収まること(行, ステップ数)?;
        }
        Ok(())
    }
}

/// @purpose @see 依存も副作用も持たない純粋な検査のため自由関数として置く(CLAUDE.md「自由関数の許容2条件」(a))。
fn check行1つが格子の長さに収まること(行: &[u8], ステップ数: usize) -> Result<(), 資源の確認Error> {
    if 行.len() != ステップ数 {
        return Err(資源の確認Error::件数が期待と違う {
            フィールド名: "トラックの格子.行一覧の1行",
            期待件数: ステップ数,
            実際件数: 行.len(),
        });
    }
    for セル in 行 {
        check整数が範囲内であること("トラックの格子.行一覧のセル", i64::from(*セル), i64::from(格子のセルの値の下限), i64::from(格子のセルの値の上限))?;
    }
    Ok(())
}
