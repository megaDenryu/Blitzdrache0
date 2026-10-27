//! 物語帳のコマンドの素データの変換Error: コマンドの素データを物語帳Commandへ変換できない理由。

use blitz_story_editing_core::{ブロック識別子の生成Error, 登場人物識別子の生成Error, 章識別子の生成Error};

/// 物語帳のコマンドの素データの変換Errorとは、コマンドの素データを物語帳Commandへ変換できない理由のことである。識別子が空のときだけである。帳の状態を読む判断(名指した章が無い・識別子が重なるなど)は、道具のコアの確かめが行う。
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum 物語帳のコマンドの素データの変換Error {
    /// 章の識別子が空である。
    #[error("{0}")]
    章識別子が空(#[from] 章識別子の生成Error),
    /// ブロックの識別子が空である。
    #[error("{0}")]
    ブロック識別子が空(#[from] ブロック識別子の生成Error),
    /// 登場人物の識別子が空である。
    #[error("{0}")]
    登場人物識別子が空(#[from] 登場人物識別子の生成Error),
}
