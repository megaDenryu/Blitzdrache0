//! つながりのコマンドの素データ: ブラウザが送る、人物定義のつながりの相手の List を変える1回の操作の通信の形。欄 `種類` が4つの選択肢のどれかを表す。

use blitz_person_editing_core::{つながりCommand, つながりの相手の番号, 人物の名前, 人物の識別子, 空でない文字列};
use serde::Deserialize;

use crate::人物定義のコマンドの素データの変換error::人物定義のコマンドの素データの変換Error;

/// つながりのコマンドの素データとは、ブラウザが送る、人物定義のつながりの相手を足す・変える・消す・動かす操作の、確認の前の形のことである。選択肢と欄の名前は道具のコアの `つながりCommand` と同じである。番号は、相手の List での0からの位置である。
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[cfg_attr(feature = "typescript", derive(ts_rs::TS))]
#[serde(tag = "種類")]
pub enum つながりのコマンドの素データ {
    /// つながりの相手を足す。
    相手を足す {
        /// 足した相手が持つ番号。いまの相手の数と同じなら末尾へ足す。
        位置: usize,
        /// 相手のキャラのID。
        相手: String,
        /// 相手の名前の控え。書かないときは null である。
        名前の控え: Option<String>,
        /// 相手との関係の文。書かないときは null である。
        関係: Option<String>,
    },
    /// つながりの相手の名前の控えと関係を置き換える。
    相手を変える {
        /// 変える相手の番号。
        番号: usize,
        /// 新しい名前の控え。書かないときは null である。
        名前の控え: Option<String>,
        /// 新しい関係。書かないときは null である。
        関係: Option<String>,
    },
    /// つながりの相手を消す。
    相手を消す {
        /// 消す相手の番号。
        番号: usize,
    },
    /// つながりの相手を別の位置へ動かす。
    相手を動かす {
        /// 動かす相手の番号。
        番号: usize,
        /// 動かした後に相手が持つ番号。
        先の番号: usize,
    },
}

impl つながりのコマンドの素データ {
    pub(crate) fn try_intoつながりcommand(self) -> Result<つながりCommand, 人物定義のコマンドの素データの変換Error> {
        Ok(match self {
            Self::相手を足す { 位置, 相手, 名前の控え, 関係 } => つながりCommand::相手を足す {
                位置: つながりの相手の番号::from位置(位置),
                相手: 人物の識別子::try_new(相手)?,
                名前の控え: 名前の控え.map(人物の名前::try_new).transpose()?,
                関係: 関係.map(空でない文字列::try_new).transpose()?,
            },
            Self::相手を変える { 番号, 名前の控え, 関係 } => つながりCommand::相手を変える {
                番号: つながりの相手の番号::from位置(番号),
                名前の控え: 名前の控え.map(人物の名前::try_new).transpose()?,
                関係: 関係.map(空でない文字列::try_new).transpose()?,
            },
            Self::相手を消す { 番号 } => つながりCommand::相手を消す {
                番号: つながりの相手の番号::from位置(番号)
            },
            Self::相手を動かす { 番号, 先の番号 } => つながりCommand::相手を動かす {
                番号: つながりの相手の番号::from位置(番号),
                先の番号: つながりの相手の番号::from位置(先の番号),
            },
        })
    }
}
