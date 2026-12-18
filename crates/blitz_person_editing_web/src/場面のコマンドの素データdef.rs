//! @explain 場面のコマンドの素データ: ブラウザが送る、人物定義の会話の場面の List と場面の欄を変える1回の操作の通信の形。欄 `種類` が6つの選択肢のどれかを表す。

use blitz_person_editing_core::{場所の名前, 場面Command, 場面の番号, 空でない文字列};
use serde::Deserialize;

use crate::人物定義のコマンドの素データの変換error::人物定義のコマンドの素データの変換Error;
use crate::会話の場面の素データdef::会話の場面の素データ;
use crate::場面の条件の素データdef::場面の条件の素データ;

/// @explain @coupled @contract 場面のコマンドの素データとは、ブラウザが送る、人物定義の会話の場面を足す・消す・動かす操作と、場面の条件・居場所・様子を変える操作の、確認の前の形のことである。選択肢と欄の名前は道具のコアの `場面Command` と同じである。番号は、場面の List での0からの位置である。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "種類")]
pub enum 場面のコマンドの素データ {
    場面を足す {
        /// @explain 足した場面が持つ番号。いまの場面の数と同じなら末尾へ足す。
        位置: usize,
        場面: 会話の場面の素データ,
    },
    場面を消す {
        番号: usize,
    },
    場面を動かす {
        番号: usize,
        先の番号: usize,
    },
    場面の条件を変える {
        番号: usize,
        条件: 場面の条件の素データ,
    },
    場面の居場所を変える {
        番号: usize,
        /// @contract 新しい居場所。書かないときは null である。
        居場所: Option<String>,
    },
    場面の様子を変える {
        番号: usize,
        /// @contract 新しい様子。書かないときは null である。
        様子: Option<String>,
    },
}

impl 場面のコマンドの素データ {
    pub(crate) fn try_into場面command(self) -> Result<場面Command, 人物定義のコマンドの素データの変換Error> {
        Ok(match self {
            Self::場面を足す { 位置, 場面 } => 場面Command::場面を足す {
                位置: 場面の番号::from位置(位置),
                場面: 場面.try_into会話の場面()?,
            },
            Self::場面を消す { 番号 } => 場面Command::場面を消す { 番号: 場面の番号::from位置(番号) },
            Self::場面を動かす { 番号, 先の番号 } => 場面Command::場面を動かす {
                番号: 場面の番号::from位置(番号),
                先の番号: 場面の番号::from位置(先の番号),
            },
            Self::場面の条件を変える { 番号, 条件 } => 場面Command::場面の条件を変える {
                番号: 場面の番号::from位置(番号),
                条件: 条件.try_into場面の条件()?,
            },
            Self::場面の居場所を変える { 番号, 居場所 } => 場面Command::場面の居場所を変える {
                番号: 場面の番号::from位置(番号),
                居場所: 居場所.map(場所の名前::try_new).transpose()?,
            },
            Self::場面の様子を変える { 番号, 様子 } => 場面Command::場面の様子を変える {
                番号: 場面の番号::from位置(番号),
                様子: 様子.map(空でない文字列::try_new).transpose()?,
            },
        })
    }
}
