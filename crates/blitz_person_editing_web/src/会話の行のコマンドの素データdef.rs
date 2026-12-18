//! @explain 会話の行のコマンドの素データ: ブラウザが送る、人物定義の会話の場面の会話の行を変える1回の操作の通信の形。欄 `種類` が4つの選択肢のどれかを表す。

use blitz_person_editing_core::{会話の行Command, 会話の行の番号, 場面の番号, 空でない文字列};
use serde::Deserialize;

use crate::人物定義のコマンドの素データの変換error::人物定義のコマンドの素データの変換Error;
use crate::会話の種類の素データkind::会話の種類の素データKind;

/// @explain @coupled @purpose 会話の行のコマンドの素データとは、ブラウザが送る、人物定義の会話の場面の会話の行を足す・変える・消す・動かす操作の、確認の前の形のことである。選択肢と欄の名前は道具のコアの `会話の行Command` と同じである。ただし、1回目か2回目かを表す欄は、タグの欄 `種類` と重なるので、欄 `会話の種類` と書く。場面と行の番号は、List での0からの位置である。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "種類")]
pub enum 会話の行のコマンドの素データ {
    会話の行を足す {
        場面: usize,
        会話の種類: 会話の種類の素データKind,
        /// @explain 足した行が持つ番号。いまの行の数と同じなら末尾へ足す。
        位置: usize,
        話者: String,
        文: String,
    },
    会話の行を変える {
        場面: usize,
        会話の種類: 会話の種類の素データKind,
        行: usize,
        話者: String,
        文: String,
    },
    会話の行を消す {
        場面: usize,
        会話の種類: 会話の種類の素データKind,
        行: usize,
    },
    会話の行を動かす {
        場面: usize,
        会話の種類: 会話の種類の素データKind,
        行: usize,
        先の位置: usize,
    },
}

impl 会話の行のコマンドの素データ {
    pub(crate) fn try_into会話の行command(self) -> Result<会話の行Command, 人物定義のコマンドの素データの変換Error> {
        Ok(match self {
            Self::会話の行を足す { 場面, 会話の種類, 位置, 話者, 文 } => 会話の行Command::会話の行を足す {
                場面: 場面の番号::from位置(場面),
                種類: 会話の種類.into会話の種類kind(),
                位置: 会話の行の番号::from位置(位置),
                話者: 空でない文字列::try_new(話者)?,
                文: 空でない文字列::try_new(文)?,
            },
            Self::会話の行を変える { 場面, 会話の種類, 行, 話者, 文 } => 会話の行Command::会話の行を変える {
                場面: 場面の番号::from位置(場面),
                種類: 会話の種類.into会話の種類kind(),
                行: 会話の行の番号::from位置(行),
                話者: 空でない文字列::try_new(話者)?,
                文: 空でない文字列::try_new(文)?,
            },
            Self::会話の行を消す { 場面, 会話の種類, 行 } => 会話の行Command::会話の行を消す {
                場面: 場面の番号::from位置(場面),
                種類: 会話の種類.into会話の種類kind(),
                行: 会話の行の番号::from位置(行),
            },
            Self::会話の行を動かす { 場面, 会話の種類, 行, 先の位置 } => 会話の行Command::会話の行を動かす {
                場面: 場面の番号::from位置(場面),
                種類: 会話の種類.into会話の種類kind(),
                行: 会話の行の番号::from位置(行),
                先の位置: 会話の行の番号::from位置(先の位置),
            },
        })
    }
}
