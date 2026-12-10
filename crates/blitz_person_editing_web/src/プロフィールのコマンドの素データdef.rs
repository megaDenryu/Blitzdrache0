//! プロフィールのコマンドの素データ: ブラウザが送る、人物定義のプロフィールを変える1回の操作の通信の形。欄 `種類` が3つの選択肢のどれかを表す。

use blitz_person_editing_core::{プロフィールCommand, 改行を含まない文字列, 空でない文字列};
use serde::Deserialize;

use crate::人物定義のコマンドの素データの変換error::人物定義のコマンドの素データの変換Error;

/// プロフィールのコマンドの素データとは、ブラウザが送る、人物定義のプロフィールの設定・口調・劇薬の種のどれか1つを変える操作の、確認の前の形のことである。選択肢と欄の名前は道具のコアの `プロフィールCommand` と同じである。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "種類")]
pub enum プロフィールのコマンドの素データ {
    /// プロフィールの設定を変える。
    設定を変える {
        /// 新しい設定。書かないことにするときは null である。
        設定: Option<String>,
    },
    /// プロフィールの口調を変える。
    口調を変える {
        /// 新しい口調。書かないことにするときは null である。
        口調: Option<String>,
    },
    /// プロフィールの劇薬の種を変える。
    劇薬の種を変える {
        /// 新しい劇薬の種。改行を含めない。書かないことにするときは null である。
        劇薬の種: Option<String>,
    },
}

impl プロフィールのコマンドの素データ {
    pub(crate) fn try_intoプロフィールcommand(self) -> Result<プロフィールCommand, 人物定義のコマンドの素データの変換Error> {
        Ok(match self {
            Self::設定を変える { 設定 } => プロフィールCommand::設定を変える {
                設定: 設定.map(空でない文字列::try_new).transpose()?,
            },
            Self::口調を変える { 口調 } => プロフィールCommand::口調を変える {
                口調: 口調.map(空でない文字列::try_new).transpose()?,
            },
            Self::劇薬の種を変える { 劇薬の種 } => プロフィールCommand::劇薬の種を変える {
                劇薬の種: 劇薬の種.map(改行を含まない文字列::try_new).transpose()?,
            },
        })
    }
}
