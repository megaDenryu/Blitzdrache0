//! 動機のコマンドの素データ: ブラウザが送る、人物定義の動機を変える1回の操作の通信の形。欄 `種類` が4つの選択肢のどれかを表す。

use blitz_person_editing_core::{動機Command, 空でない文字列};
use serde::Deserialize;

use crate::人物定義のコマンドの素データの変換error::人物定義のコマンドの素データの変換Error;
use crate::変える手の素データkind::変える手の素データKind;

/// 動機のコマンドの素データとは、ブラウザが送る、人物定義の動機の核と変える手を変える操作の、検証の前の形のことである。選択肢と欄の名前は道具のコアの `動機Command` と同じである。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "種類")]
pub enum 動機のコマンドの素データ {
    /// 動機の核を変える。動機が無ければ、変える手を持たない動機を作る。
    動機の核を変える {
        /// 新しい核。動機ごと書かないことにするときは null である。変える手が残るときは断られる。
        核: Option<String>,
    },
    /// 動機に変える手を足す。
    変える手を足す {
        /// 足す手の種類。
        手: 変える手の素データKind,
        /// 足す手の中身。
        中身: String,
    },
    /// 動機の変える手の中身を変える。
    変える手の中身を変える {
        /// 中身を変える手の種類。
        手: 変える手の素データKind,
        /// 新しい中身。
        中身: String,
    },
    /// 動機の変える手を消す。
    変える手を消す {
        /// 消す手の種類。
        手: 変える手の素データKind,
    },
}

impl 動機のコマンドの素データ {
    pub(crate) fn try_into動機command(self) -> Result<動機Command, 人物定義のコマンドの素データの変換Error> {
        Ok(match self {
            Self::動機の核を変える { 核 } => 動機Command::動機の核を変える {
                核: 核.map(空でない文字列::try_new).transpose()?,
            },
            Self::変える手を足す { 手, 中身 } => 動機Command::変える手を足す {
                手: 手.into変える手kind(),
                中身: 空でない文字列::try_new(中身)?,
            },
            Self::変える手の中身を変える { 手, 中身 } => 動機Command::変える手の中身を変える {
                手: 手.into変える手kind(),
                中身: 空でない文字列::try_new(中身)?,
            },
            Self::変える手を消す { 手 } => 動機Command::変える手を消す { 手: 手.into変える手kind() },
        })
    }
}
