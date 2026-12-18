//! @explain 見出しのコマンドの素データ: ブラウザが送る、人物定義の見出しを変える1回の操作の通信の形。欄 `種類` が3つの選択肢のどれかを表す。

use blitz_person_editing_core::{人物の名前, 人物の識別子, 空でない文字列, 見出しCommand};
use serde::Deserialize;

use crate::人物定義のコマンドの素データの変換error::人物定義のコマンドの素データの変換Error;

/// @explain @coupled 見出しのコマンドの素データとは、ブラウザが送る、人物定義の見出しの名前・作者・キャラのIDのどれか1つを変える操作の、確認の前の形のことである。選択肢と欄の名前は道具のコアの `見出しCommand` と同じである。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "種類")]
pub enum 見出しのコマンドの素データ {
    名前を変える {
        名前: String,
    },
    作者を変える {
        /// @contract 新しい作者。作者を書かないことにするときは null である。
        作者: Option<String>,
    },
    /// @explain @contract 見出しのキャラのIDを新しい識別子へ振り直す。新しい識別子はブラウザが UUID バージョン4で作って載せる。
    キャラのIDを振り直す {
        /// @contract 新しいキャラのID。小文字の16進とハイフンの36文字である。
        新しい識別子: String,
    },
}

impl 見出しのコマンドの素データ {
    pub(crate) fn try_into見出しcommand(self) -> Result<見出しCommand, 人物定義のコマンドの素データの変換Error> {
        Ok(match self {
            Self::名前を変える { 名前 } => 見出しCommand::名前を変える { 名前: 人物の名前::try_new(名前)? },
            Self::作者を変える { 作者 } => 見出しCommand::作者を変える {
                作者: 作者.map(空でない文字列::try_new).transpose()?,
            },
            Self::キャラのIDを振り直す { 新しい識別子 } => 見出しCommand::キャラのIDを振り直す {
                新しい識別子: 人物の識別子::try_new(新しい識別子)?,
            },
        })
    }
}
