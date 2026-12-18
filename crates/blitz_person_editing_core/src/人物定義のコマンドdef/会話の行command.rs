//! @explain 会話の行Command: 人物定義の会話の場面の、1回目か2回目の会話の行を変えるコマンド。

use blitz_design::{MCommand, MStateMachineCommandInput, M不変Data};
use blitz_editor_core::操作の名前;

use crate::{会話の種類Kind, 会話の行の番号, 場面の番号, 空でない文字列};

/// @explain @contract 会話の行Commandとは、人物定義の会話の場面が持つ会話の行を足す・変える・消す・動かす操作を、名前と欄を持つ値で表したもののことである。場面の番号か行の番号が List の範囲の外のときは、確認で断る。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum 会話の行Command {
    会話の行を足す {
        場面: 場面の番号,
        種類: 会話の種類Kind,
        /// @contract 足した行が持つ番号。いまの行の数と同じなら末尾へ足し、それより大きければ断る。
        位置: 会話の行の番号,
        話者: 空でない文字列,
        文: 空でない文字列,
    },
    会話の行を変える {
        場面: 場面の番号,
        種類: 会話の種類Kind,
        行: 会話の行の番号,
        話者: 空でない文字列,
        文: 空でない文字列,
    },
    会話の行を消す {
        場面: 場面の番号,
        種類: 会話の種類Kind,
        行: 会話の行の番号,
    },
    会話の行を動かす {
        場面: 場面の番号,
        種類: 会話の種類Kind,
        行: 会話の行の番号,
        先の位置: 会話の行の番号,
    },
}

impl M不変Data for 会話の行Command {}
impl MStateMachineCommandInput for 会話の行Command {}
impl MCommand for 会話の行Command {}

impl 会話の行Command {
    /// @purpose 取り消しとやり直しのメニューに出す、利用者が読んで何が戻るか分かる操作の名前。
    pub fn 操作の名前(&self) -> 操作の名前 {
        操作の名前::from文字列(match self {
            Self::会話の行を足す { .. } => "会話の行を足す",
            Self::会話の行を変える { .. } => "会話の行を変える",
            Self::会話の行を消す { .. } => "会話の行を消す",
            Self::会話の行を動かす { .. } => "会話の行を動かす",
        })
    }
}
